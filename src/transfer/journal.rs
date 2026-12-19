//! Cada lote usa seu próprio diretório. O plano é gravado uma vez, o ponto
//! de recuperação é pequeno mesmo quando há milhares de arquivos no lote.
//! Um lock impede que outra janela trate um trabalho ativo como interrompido.
use super::{private_dir, History, Request, Store};
use crate::locale::tr;
use crate::operations::{exists, Operation, Stage, Stamp};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::fs::{self, File};
use std::path::{Path, PathBuf};

fn read<T: DeserializeOwned>(file: &Path) -> Result<T, String> {
    let input = File::open(file).map_err(|e| e.to_string())?;
    serde_json::from_reader(std::io::BufReader::new(input)).map_err(|e| e.to_string())
}

fn save<T: Serialize + ?Sized>(file: &Path, value: &T) -> Result<(), String> {
    let write = || -> std::io::Result<()> {
        let parent = file.parent().unwrap();
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        let data = serde_json::to_vec(value)?;
        std::io::Write::write_all(&mut temp, &data)?;
        temp.as_file().sync_all()?;
        temp.persist(file)?;
        #[cfg(unix)]
        File::open(parent)?.sync_all()?;
        Ok(())
    };
    write().map_err(|e| {
        crate::localized!(
            "Não foi possível salvar o diário em {} · {e}",
            "Cannot save journal to {} · {e}",
            file.display()
        )
    })
}

#[derive(Default, Clone, Serialize, Deserialize)]
struct Checkpoint {
    index: usize,
    operation: Option<Operation>,
    before: Option<Stamp>,
    #[serde(with = "crate::encoded_path")]
    partial: PathBuf,
    #[serde(with = "crate::encoded_path")]
    original: PathBuf,
}

pub(super) struct Journal {
    path: PathBuf,
    _lock: File,
    current: Checkpoint,
}

#[derive(Clone, Debug)]
pub struct Recovery {
    pub directory: PathBuf,
    pub operation: Operation,
    pub remaining: usize,
    pub original: Option<PathBuf>,
    pub partial: Option<PathBuf>,
    pub retry: Option<Request>,
}

impl Journal {
    pub(super) fn start(store: &Store, requests: &[Request]) -> Result<Self, String> {
        let parent = store.root.join("pending");
        private_dir(&store.root)?;
        private_dir(&parent)?;
        let temp = tempfile::Builder::new()
            .prefix("job-")
            .tempdir_in(&parent)
            .map_err(|e| e.to_string())?;
        let lock = File::create_new(temp.path().join("lock")).map_err(|e| e.to_string())?;
        lock.try_lock().map_err(|e| e.to_string())?;
        save(&temp.path().join("plan.json"), requests)?;
        let current = Checkpoint::default();
        save(&temp.path().join("current.json"), &current)?;
        Ok(Self {
            path: temp.keep(),
            _lock: lock,
            current,
        })
    }

    pub(super) fn before(&mut self, index: usize, operation: &Operation) -> Result<(), String> {
        self.current = Checkpoint {
            index,
            operation: Some(operation.clone()),
            before: Stamp::read(operation.source()).ok(),
            ..Default::default()
        };
        save(&self.path.join("current.json"), &self.current)
    }

    pub(super) fn stage(&mut self, stage: &Stage) -> Result<(), String> {
        match stage {
            Stage::Staging(path) => self.current.partial = path.clone(),
            Stage::RemovingSource(path) => self.current.original = path.clone(),
            _ => return Ok(()),
        }
        save(&self.path.join("current.json"), &self.current)
    }

    pub(super) fn next(&mut self, index: usize) -> Result<(), String> {
        self.current = Checkpoint {
            index,
            ..Default::default()
        };
        save(&self.path.join("current.json"), &self.current)
    }

    pub(super) fn finish(self, store: &Store, history: &History) -> Result<(), String> {
        let folder = store.root.join("history");
        private_dir(&folder)?;
        let key = self.path.file_name().unwrap().to_string_lossy();
        let file = folder.join(format!("{:020}-{key}.json", history.time));
        save(&file, history)?;
        remove_records(&self.path, self._lock)?;
        // Os registros contêm nomes locais. Limite o espaço e a retenção.
        let mut files = history_files(&folder)?;
        files.sort_unstable();
        for path in files.iter().rev().skip(100) {
            let _ = fs::remove_file(path);
        }
        Ok(())
    }
}

fn remove_records(directory: &Path, lock: File) -> Result<(), String> {
    // Não usar remoção recursiva em caminhos lidos do diário.
    for file in ["current.json", "plan.json", "lock"] {
        match fs::remove_file(directory.join(file)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(error.to_string())
            }
            _ => {}
        }
    }
    // O Windows só conclui a remoção do arquivo de lock ao fechar o handle.
    drop(lock);
    fs::remove_dir(directory).map_err(|e| e.to_string())
}

fn history_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    if !exists(root)? {
        return Ok(vec![]);
    }
    let files = fs::read_dir(root).map_err(|e| e.to_string())?;
    Ok(files
        .flatten()
        .map(|f| f.path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "json")
                && path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().contains("-job-"))
                && path.symlink_metadata().is_ok_and(|m| m.is_file())
        })
        .collect())
}

fn check_temporary(folder: &Path, sibling: Option<&Path>) -> Option<PathBuf> {
    if !folder
        .file_name()?
        .as_encoded_bytes()
        .starts_with(b".rustfiles-")
        || folder.parent() != sibling?.parent()
        || !folder.symlink_metadata().is_ok_and(|m| m.is_dir())
    {
        return None;
    }
    Some(folder.to_owned())
}

impl Store {
    pub fn history(&self) -> Result<Vec<History>, String> {
        let mut files = history_files(&self.root.join("history"))?;
        files.sort_unstable();
        files
            .iter()
            .rev()
            .take(100)
            .map(|path| read(path))
            .collect()
    }

    pub fn interrupted(&self) -> Result<Vec<Recovery>, String> {
        let parent = self.root.join("pending");
        if !exists(&parent)? {
            return Ok(vec![]);
        }
        let mut entries = vec![];
        let dirs = fs::read_dir(&parent).map_err(|e| e.to_string())?;
        for dir in dirs {
            let dir = dir.map_err(|e| e.to_string())?;
            if !dir.file_name().as_encoded_bytes().starts_with(b"job-")
                || !dir.file_type().is_ok_and(|f| f.is_dir())
            {
                continue;
            }
            let directory = dir.path();
            let Ok(lock) = File::open(directory.join("lock")) else {
                continue;
            };
            if lock.try_lock().is_err() {
                continue;
            }
            let path = directory.join("current.json");
            if !exists(&path)? {
                continue;
            }
            let current: Checkpoint = read(&path)?;
            let plan: Vec<Request> = read(&directory.join("plan.json"))?;
            let Some(step) = plan.get(current.index) else {
                remove_records(&directory, lock)?;
                continue;
            };
            let operation = current.operation.unwrap_or_else(|| step.operation.clone());
            let original = check_temporary(&current.original, Some(operation.source()))
                .map(|p| p.join("item"))
                .filter(|p| p.symlink_metadata().is_ok());
            let partial = check_temporary(&current.partial, operation.target());
            // Não repetir exclusões, substituições nem movimentos automaticamente.
            // Uma nova cópia fica disponível somente com a mesma origem e destino livre.
            let retry = match &operation {
                Operation::Copy(source, target)
                    if !exists(target)?
                        && current
                            .before
                            .as_ref()
                            .is_some_and(|saved| saved.check(source, false).is_ok()) =>
                {
                    Some(Request {
                        operation: operation.clone(),
                        expected: current.before,
                        restore: None,
                    })
                }
                _ => None,
            };
            entries.push(Recovery {
                directory,
                operation,
                remaining: plan.len() - current.index,
                original,
                partial,
                retry,
            });
        }
        Ok(entries)
    }

    pub fn dismiss(&self, recovery: &Recovery) -> Result<(), String> {
        let dir = &recovery.directory;
        if dir.parent() != Some(self.root.join("pending").as_path())
            || !dir
                .file_name()
                .is_some_and(|v| v.as_encoded_bytes().starts_with(b"job-"))
            || !dir.symlink_metadata().is_ok_and(|m| m.is_dir())
        {
            return Err(tr("Registro inválido.").into());
        }
        let lock = File::open(dir.join("lock")).map_err(|e| e.to_string())?;
        lock.try_lock()
            .map_err(|_| tr("Operação ativa em outra janela."))?;
        remove_records(dir, lock)
    }
}
