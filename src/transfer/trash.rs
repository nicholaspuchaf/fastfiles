//! Lixeira pessoal do Linux. Uma entrada só é oferecida para restauração
//! quando o arquivo e o respectivo .trashinfo estão presentes.
use super::private_dir;
use crate::locale::tr;
use crate::operations::exists;
use chrono::Local;
use percent_encoding::{percent_decode_str, percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::ffi::OsStringExt;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrashEntry {
    #[serde(with = "crate::encoded_path")]
    pub stored: PathBuf,
    #[serde(with = "crate::encoded_path")]
    pub original: PathBuf,
    pub deleted: String,
}

#[derive(Clone)]
pub struct Trash {
    root: PathBuf,
}

impl Trash {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn info(&self, stored: &Path) -> Result<PathBuf, String> {
        if stored.parent() != Some(self.root.join("files").as_path()) {
            return Err(tr("O item não está na lixeira pessoal.").into());
        }
        let mut name = stored.file_name().ok_or(tr("Nome inválido."))?.to_owned();
        name.push(".trashinfo");
        Ok(self.root.join("info").join(name))
    }

    fn open(&self) -> Result<(), String> {
        private_dir(&self.root)?;
        private_dir(&self.root.join("info"))?;
        private_dir(&self.root.join("files"))
    }

    pub(super) fn reserve(&self, path: &Path) -> Result<TrashEntry, String> {
        let name = path.file_name().ok_or(tr("Origem inválida."))?;
        let parent = path.parent().ok_or(tr("Origem inválida."))?;
        let original = parent.canonicalize().map_err(|e| e.to_string())?.join(name);
        self.open()?;
        let trash = self.root.canonicalize().map_err(|e| e.to_string())?;
        if original.starts_with(&trash) || trash.starts_with(&original) {
            return Err(tr("Não é possível enviar a lixeira para ela mesma.").into());
        }
        fs::symlink_metadata(&original).map_err(|e| e.to_string())?;
        let deleted = Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
        const SAFE: &percent_encoding::AsciiSet = &NON_ALPHANUMERIC
            .remove(b'/')
            .remove(b'.')
            .remove(b'-')
            .remove(b'_')
            .remove(b'~');
        #[cfg(windows)]
        if original.to_str().is_none() {
            return Err(tr("Nome inválido.").into());
        }
        let encoded = percent_encode(original.as_os_str().as_encoded_bytes(), SAFE);
        let body = format!("[Trash Info]\nPath={encoded}\nDeletionDate={deleted}\n");
        for suffix in 0..10_000 {
            // Reserve espaço para o sufixo e a extensão do arquivo de metadados.
            #[cfg(windows)]
            let mut key =
                OsString::from(name.to_string_lossy().chars().take(110).collect::<String>());
            #[cfg(unix)]
            let mut key =
                OsString::from_vec(name.as_encoded_bytes()[..name.len().min(230)].to_vec());
            if suffix != 0 {
                key.push(format!(".{suffix}"));
            }
            let stored = self.root.join("files").join(key);
            let info = self.info(&stored)?;
            if exists(&stored)? || exists(&info)? {
                continue;
            }
            let mut tmp = tempfile::NamedTempFile::new_in(self.root.join("info"))
                .map_err(|e| e.to_string())?;
            tmp.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
            tmp.as_file().sync_all().map_err(|e| e.to_string())?;
            match tmp.persist_noclobber(&info) {
                Ok(_) => {
                    return Ok(TrashEntry {
                        stored,
                        original,
                        deleted,
                    })
                }
                Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.to_string()),
            }
        }
        Err(tr("Não foi possível reservar um nome na lixeira.").into())
    }

    fn read(&self, stored: PathBuf) -> Result<TrashEntry, String> {
        let info = self.info(&stored)?;
        let meta = fs::symlink_metadata(&info).map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() > 65536 {
            return Err(tr("Metadados da lixeira inválidos.").into());
        }
        let text = fs::read_to_string(&info).map_err(|e| e.to_string())?;
        let mut lines = text.lines();
        if lines.next() != Some("[Trash Info]") {
            return Err(tr("Entrada de lixeira inválida.").into());
        }
        let mut values = lines.filter_map(|s| s.split_once('='));
        let location = values
            .clone()
            .find(|p| p.0 == "Path")
            .ok_or(tr("Falta o caminho original."))?
            .1;
        #[cfg(windows)]
        let original = PathBuf::from(
            percent_decode_str(location)
                .decode_utf8()
                .map_err(|_| tr("Nome inválido."))?
                .as_ref(),
        );
        #[cfg(unix)]
        let original = PathBuf::from(OsString::from_vec(percent_decode_str(location).collect()));
        if !original.is_absolute()
            || original.file_name().is_none()
            || original.as_os_str().as_encoded_bytes().contains(&0)
            || original.components().any(|c| c == Component::ParentDir)
            || original.starts_with(&self.root)
        {
            return Err(tr("Destino de restauração inválido.").into());
        }
        let deleted = values
            .find(|p| p.0 == "DeletionDate")
            .map_or("", |p| p.1)
            .to_owned();
        Ok(TrashEntry {
            stored,
            original,
            deleted,
        })
    }

    pub(super) fn check(&self, entry: &TrashEntry) -> Result<(), String> {
        self.open()?;
        if self.read(entry.stored.clone())? != *entry {
            return Err(tr("A entrada da lixeira mudou. Atualize a lista.").into());
        }
        Ok(())
    }

    pub(super) fn forget(&self, entry: &TrashEntry) -> Result<(), String> {
        self.check(entry)?;
        if exists(&entry.stored)? {
            return Err(tr("O item ainda está na lixeira.").into());
        }
        fs::remove_file(self.info(&entry.stored)?).map_err(|e| e.to_string())
    }

    pub fn list(&self) -> Result<Vec<TrashEntry>, String> {
        if !exists(&self.root)? {
            return Ok(vec![]);
        }
        self.open()?;
        let mut items = Vec::new();
        for entry in fs::read_dir(self.root.join("files")).map_err(|e| e.to_string())? {
            let stored = entry.map_err(|e| e.to_string())?.path();
            if let Ok(item) = self.read(stored) {
                items.push(item);
            }
        }
        items.sort_by(|a, b| {
            b.deleted
                .cmp(&a.deleted)
                .then_with(|| a.original.cmp(&b.original))
        });
        Ok(items)
    }
}
