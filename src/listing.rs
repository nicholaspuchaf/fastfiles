use crate::locale::tr;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::thread;
use std::time::SystemTime;

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

#[derive(Default)]
pub struct Listing {
    pub archive: Option<(PathBuf, bool)>,
    pub entries: Vec<Entry>,
    pub loading: bool,
    pub error: Option<String>,
    responses: Option<Receiver<Update>>,
    lifetime: Arc<()>,
}

enum Update {
    Archive(PathBuf, bool, Vec<Entry>, Option<String>),
    Batch(Vec<Entry>),
    Finished(Vec<Entry>, Option<String>),
}

struct Request {
    path: PathBuf,
    recursive: bool,
    hidden: bool,
    lifetime: Weak<()>,
    reply: Sender<Update>,
}

impl Listing {
    pub fn load(&mut self, path: PathBuf) {
        self.start(path, false, true);
    }

    /// O filtro pode mudar enquanto a árvore chega. Uma nova leitura ou
    /// o fechamento da aba invalida a tarefa anterior pelo próprio canal.
    pub fn search(&mut self, path: PathBuf, hidden: bool) {
        self.start(path, true, hidden);
    }

    fn start(&mut self, path: PathBuf, recursive: bool, hidden: bool) {
        // Cada leitura tem seu próprio canal para descartar respostas antigas.
        let (reply, responses) = mpsc::channel();
        *self = Self {
            responses: Some(responses),
            loading: true,
            ..Self::default()
        };
        let request = Request {
            path,
            recursive,
            hidden,
            lifetime: Arc::downgrade(&self.lifetime),
            reply,
        };
        if workers(recursive).send(request).is_err() {
            self.finish(Some(tr("Não foi possível iniciar a leitura.").into()));
        }
    }

    fn finish(&mut self, error: Option<String>) {
        self.loading = false;
        self.error = error;
        self.responses = None;
    }

    /// Aplica os resultados disponíveis sem bloquear. Retorna se a tela mudou.
    pub fn poll(&mut self) -> bool {
        let Some(responses) = &self.responses else {
            return false;
        };
        let mut changed = false;
        loop {
            match responses.try_recv() {
                Ok(Update::Archive(root, encrypted, entries, error)) => {
                    self.archive = Some((root, encrypted));
                    self.entries = entries;
                    self.finish(error);
                    return true;
                }
                Ok(Update::Batch(batch)) => {
                    self.entries.extend(batch);
                    changed = true;
                }
                Ok(Update::Finished(sorted, error)) => {
                    self.entries = sorted;
                    self.finish(error);
                    return true;
                }
                Err(TryRecvError::Empty) => return changed,
                Err(TryRecvError::Disconnected) => {
                    self.finish(Some(tr("Leitura interrompida.").into()));
                    return true;
                }
            }
        }
    }
}

fn workers(recursive: bool) -> &'static Sender<Request> {
    static QUEUE: OnceLock<Sender<Request>> = OnceLock::new();
    static SEARCH: OnceLock<Sender<Request>> = OnceLock::new();
    // Uma busca grande não ocupa as duas vagas dedicadas à navegação.
    let queue = if recursive { &SEARCH } else { &QUEUE };
    queue.get_or_init(|| {
        let (sender, receiver) = mpsc::channel::<Request>();
        let receiver = Arc::new(Mutex::new(receiver));
        for _ in 0..2 {
            let queue = receiver.clone();
            thread::spawn(move || loop {
                // Liberar a fila antes de ler permite duas leituras simultâneas.
                let request = queue.lock().unwrap().recv();
                match request {
                    Ok(request) => request.read(),
                    Err(_) => break,
                }
            });
        }
        sender
    })
}

impl Request {
    fn cancelled(&self) -> bool {
        // Só a listagem ativa mantém a referência forte.
        self.lifetime.strong_count() == 0
    }

    fn read(self) {
        let mut entries = Vec::new();
        let mut first_error = None;
        let mut sent = 0;
        let mut folders = vec![self.path.clone()];
        while let Some(folder) = folders.pop() {
            if self.cancelled() {
                return;
            }
            let directory = match fs::read_dir(&folder) {
                Ok(directory) => directory,
                Err(error) => {
                    if folder == self.path {
                        if let Some(root) = folder
                            .ancestors()
                            .find(|p| crate::archives::supported(p) && p.is_file())
                        {
                            let update = match crate::archives::list(
                                root,
                                &folder,
                                self.recursive,
                                self.hidden,
                            ) {
                                Ok((entries, encrypted)) => {
                                    Update::Archive(root.to_owned(), encrypted, entries, None)
                                }
                                Err(e) => Update::Archive(
                                    root.to_owned(),
                                    false,
                                    vec![],
                                    Some(e.to_string()),
                                ),
                            };
                            let _ = self.reply.send(update);
                            return;
                        }
                    }
                    first_error.get_or_insert_with(|| format!("{} · {error}", folder.display()));
                    continue;
                }
            };
            for item in directory {
                if self.cancelled() {
                    return;
                }
                let item = match item {
                    Ok(item) => item,
                    Err(error) => {
                        first_error.get_or_insert_with(|| error.to_string());
                        continue;
                    }
                };
                if !self.hidden && item.file_name().as_encoded_bytes().starts_with(b".") {
                    continue;
                }
                let path = item.path();
                #[cfg(unix)]
                let metadata = fs::metadata(&path).or_else(|_| item.metadata()).ok();
                // FindFirstFile já fornece os metadados, sem reabrir cada arquivo.
                #[cfg(windows)]
                let metadata = item.metadata().ok();
                if self.recursive && item.file_type().is_ok_and(|kind| kind.is_dir()) {
                    #[cfg(windows)]
                    {
                        use std::os::windows::fs::MetadataExt;
                        if metadata
                            .as_ref()
                            .is_some_and(|m| m.file_attributes() & 0x400 == 0)
                        {
                            folders.push(path.clone());
                        }
                    }
                    #[cfg(unix)]
                    folders.push(path.clone());
                }
                entries.push(Entry {
                    name: item.file_name().to_string_lossy().into_owned(),
                    path,
                    is_dir: metadata.as_ref().is_some_and(fs::Metadata::is_dir),
                    size: metadata.as_ref().map_or(0, fs::Metadata::len),
                    modified: metadata.and_then(|info| info.modified().ok()),
                });
                // Exibir a primeira tela cedo e depois reduzir o número de atualizações.
                let batch_size = if sent == 0 { 64 } else { 1024 };
                if entries.len() - sent >= batch_size {
                    let batch = entries[sent..].to_vec();
                    if self.reply.send(Update::Batch(batch)).is_err() {
                        return;
                    }
                    sent = entries.len();
                }
            }
        }
        if self.cancelled() {
            return;
        }
        crate::order::sort_entries(&mut entries);
        let _ = self.reply.send(Update::Finished(entries, first_error));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn wait(listing: &mut Listing) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while listing.loading {
            assert!(Instant::now() < deadline);
            listing.poll();
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn navigation_replaces_pending_results() {
        let mut listing = Listing::default();
        listing.load(std::env::temp_dir());
        listing.load(std::env::current_exe().unwrap());
        wait(&mut listing);
        assert!(listing.error.is_some());
        assert!(listing.entries.is_empty());
        assert!(!listing.poll());
    }

    #[test]
    #[ignore = "creates 50,000 temporary entries"]
    fn large_directory() {
        let root = std::env::temp_dir().join(format!("rustfiles-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("Z")).unwrap();
        for index in 1..50_000 {
            fs::File::create(root.join(format!("{index:05}"))).unwrap();
        }
        let mut listing = Listing::default();
        listing.load(root.clone());
        wait(&mut listing);
        fs::remove_dir_all(root).unwrap();
        assert!(listing.error.is_none());
        assert_eq!(listing.entries.len(), 50_000);
        assert_eq!(listing.entries[0].name, "Z");
        assert_eq!(listing.entries[1].name, "00001");
        assert_eq!(listing.entries[49_999].name, "49999");
    }

    #[test]
    #[cfg(unix)]
    fn recursive_filter_handles_size_date_extension_and_cycles() {
        use crate::order::{visible, SortKey};
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let child = dir.path().join("src");
        fs::create_dir(&child).unwrap();
        fs::write(child.join("File.RS"), vec![0; 1024]).unwrap();
        fs::write(child.join(".hidden.rs"), vec![0; 1024]).unwrap();
        symlink(dir.path(), child.join("loop")).unwrap();
        let mut listing = Listing::default();
        listing.search(dir.path().into(), false);
        wait(&mut listing);
        assert_eq!(listing.entries.len(), 3);
        let matches = visible(
            &listing.entries,
            "file ext:rs,toml tam:>=1KiB data:>2000-01-01",
            false,
            SortKey::Name,
            false,
            false,
        );
        assert_eq!(matches.len(), 1);
        assert_eq!(listing.entries[matches[0]].name, "File.RS");
    }
}
