//! Pastas virtuais. Os leitores só fornecem nomes e bytes. A política de
//! caminhos, limites e publicação é a mesma para todos os formatos.
mod create;
mod readers;
use crate::{listing::Entry, locale::tr};
pub use create::{compress, compress_as, Format};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MAX_BYTES: u64 = 16 << 30;
const MAX_ENTRIES: usize = 100_000;
const UNSAFE: &str = "Caminho inseguro ou tipo de arquivo não permitido.";
const LIMIT: &str = "O compactado excede os limites de segurança.";

pub fn supported(path: &Path) -> bool {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    [
        ".zip", ".7z", ".rar", ".tar", ".tar.gz", ".tgz", ".tar.zst", ".tzst", ".iso",
    ]
    .iter()
    .any(|ext| name.ends_with(ext))
}

// Validar antes de construir PathBuf, inclusive para nomes do Windows no Linux.
fn relative(name: &str) -> Result<PathBuf> {
    let mut path = PathBuf::new();
    if name.len() > 4096 || name.starts_with('/') || name.split('/').count() > 128 {
        return Err(tr(UNSAFE).into());
    }
    for part in name.trim_end_matches('/').split('/') {
        if part == "." {
            continue;
        }
        let stem = part
            .split('.')
            .next()
            .unwrap()
            .trim_end()
            .to_ascii_uppercase();
        let device = matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix)
                .is_some_and(|s| s.chars().count() == 1 && s.contains(|c: char| c.is_numeric()))
        });
        if part.is_empty()
            || part.ends_with(['.', ' '])
            || part.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
            || part.chars().any(char::is_control)
            || device
        {
            return Err(tr(UNSAFE).into());
        }
        path.push(part);
    }
    Ok(path)
}

#[derive(Default)]
struct Scan<'a> {
    index: Option<HashMap<PathBuf, Entry>>,
    target: Option<&'a Path>,
    selected: HashSet<PathBuf>,
    encrypted: bool,
    count: usize,
    bytes: u64,
    names: usize,
}

impl Scan<'_> {
    // None dispensa a leitura dos dados. Durante a verificação o destino é um sumidouro.
    fn begin(&mut self, name: &str, dir: bool, size: u64) -> Result<Option<Box<dyn Write>>> {
        let path = relative(name)?;
        if path.as_os_str().is_empty() {
            return if dir {
                Ok(None)
            } else {
                Err(tr(UNSAFE).into())
            };
        }
        self.count += 1;
        self.names += name.len();
        self.bytes = self.bytes.saturating_add(size);
        if self.count > MAX_ENTRIES || self.names > 64 << 20 || self.bytes > MAX_BYTES {
            return Err(tr(LIMIT).into());
        }
        if let Some(index) = &mut self.index {
            // ZIP pode omitir os diretórios pais.
            for parent in path.ancestors().take_while(|p| p.file_name().is_some()) {
                let is_dir = dir || parent != path;
                if let Some(old) = index.get(parent) {
                    if !old.is_dir || !is_dir {
                        return Err(tr(UNSAFE).into());
                    }
                    break;
                }
                self.names += parent.as_os_str().len();
                if index.len() >= MAX_ENTRIES || self.names > 64 << 20 {
                    return Err(tr(LIMIT).into());
                }
                index.insert(
                    parent.to_owned(),
                    Entry {
                        name: parent.file_name().unwrap().to_string_lossy().into_owned(),
                        path: parent.to_owned(),
                        is_dir,
                        size: if is_dir { 0 } else { size },
                        modified: None,
                    },
                );
            }
            return Ok(None);
        }
        let Some(root) = self.target else {
            return Ok((!dir).then(|| Box::new(io::sink()) as Box<dyn Write>));
        };
        let output = if self.selected.is_empty() {
            root.join(path)
        } else {
            let Some(base) = path.ancestors().find(|p| self.selected.contains(*p)) else {
                return Ok(None);
            };
            root.join(path.strip_prefix(base.parent().unwrap())?)
        };
        if dir {
            fs::create_dir_all(output)?;
            Ok(None)
        } else {
            fs::create_dir_all(output.parent().unwrap())?;
            Ok(Some(Box::new(File::create_new(output)?)))
        }
    }
}

// TAR comprimido exige percorrer o fluxo para descobrir as pastas. Guardar
// apenas o último índice evita repetir esse trabalho a cada duplo clique.
// A extração e a verificação sempre reabrem a origem e validam cada entrada.
struct Index {
    root: PathBuf,
    modified: SystemTime,
    length: u64,
    entries: HashMap<PathBuf, Entry>,
    encrypted: bool,
}

fn index_for(root: &Path) -> Result<Arc<Index>> {
    static LAST: Mutex<Option<Arc<Index>>> = Mutex::new(None);
    let metadata = fs::metadata(root)?;
    let modified = metadata.modified()?;
    let length = metadata.len();
    if let Some(index) = LAST.lock().unwrap().as_ref() {
        if index.root == root && index.modified == modified && index.length == length {
            return Ok(index.clone());
        }
    }
    let mut scan = Scan {
        index: Some(HashMap::new()),
        ..Default::default()
    };
    readers::read(root, "", &mut scan)?;
    let index = Arc::new(Index {
        root: root.into(),
        modified,
        length,
        entries: scan.index.unwrap(),
        encrypted: scan.encrypted,
    });
    *LAST.lock().unwrap() = Some(index.clone());
    Ok(index)
}

pub(crate) fn list(
    root: &Path,
    folder: &Path,
    recursive: bool,
    hidden: bool,
) -> Result<(Vec<Entry>, bool)> {
    let cached = index_for(root)?;
    let index = &cached.entries;
    let prefix = folder.strip_prefix(root)?;

    if prefix.file_name().is_some() && !index.get(prefix).is_some_and(|e| e.is_dir) {
        return Err(tr("Pasta inexistente.").into());
    }
    let mut entries = Vec::new();
    for entry in index.values() {
        let Ok(rest) = entry.path.strip_prefix(prefix) else {
            continue;
        };
        if rest.file_name().is_none()
            || (!recursive && rest.components().count() != 1)
            || (!hidden && rest.iter().any(|s| s.as_encoded_bytes().starts_with(b".")))
        {
            continue;
        }
        let mut entry = entry.clone();
        entry.path = root.join(entry.path);
        entries.push(entry);
    }
    crate::order::sort_entries(&mut entries);
    Ok((entries, cached.encrypted))
}

pub fn encrypted(root: &Path) -> Result<bool> {
    if root
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
    {
        return Ok(index_for(root)?.encrypted);
    }
    Ok(false)
}

pub fn verify(root: &Path, password: &str) -> Result<()> {
    readers::read(root, password, &mut Scan::default())
}

/// Uma seleção única arrastada conserva o nome. Os demais casos publicam
/// uma pasta inteira de uma só vez, sem mesclar com diretórios existentes.
pub fn extract(
    root: &Path,
    paths: &[PathBuf],
    dest: &Path,
    direct: bool,
    password: &str,
) -> Result<PathBuf> {
    let selected = paths
        .iter()
        .map(|p| p.strip_prefix(root).map(Path::to_owned))
        .collect::<std::result::Result<HashSet<_>, _>>()?;
    if selected.iter().any(|p| p.file_name().is_none()) {
        return Err(tr(UNSAFE).into());
    }
    let single = direct && selected.len() == 1;
    let name = if single {
        paths[0].file_name()
    } else {
        root.file_stem()
    }
    .ok_or(tr(UNSAFE))?;
    let mut target = dest.join(relative(name.to_str().ok_or(tr(UNSAFE))?)?);
    if !single && crate::operations::exists(&target)? {
        target.as_mut_os_string().push(".extracted");
    }
    if crate::operations::exists(&target)? {
        return Err(tr("O destino já existe.").into());
    }
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let staging = builder.prefix(".rustfiles-").tempdir_in(dest)?;
    let mut scan = Scan {
        target: Some(staging.path()),
        selected,
        ..Default::default()
    };
    readers::read(root, password, &mut scan)?;
    for path in scan.selected {
        fs::symlink_metadata(staging.path().join(path.file_name().ok_or(tr(UNSAFE))?))?;
    }
    let source = if single {
        staging.path().join(name)
    } else {
        staging.path().to_owned()
    };
    crate::operations::rename(&source, &target)?;
    Ok(target)
}

#[cfg(test)]
mod tests;
