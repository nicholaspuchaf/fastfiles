//! A varredura é iterativa e guarda os identificadores de cada entrada.
//! Voltar a consultar o mesmo nome não basta: ele pode apontar para outro inode.

use super::{describe_error, Callback, Progress, Stage};
use crate::locale::tr;
use std::collections::HashSet;
use std::fs::{self, Metadata};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq, Clone, serde::Serialize, serde::Deserialize)]
pub struct Stamp {
    pub id: (u64, u64),
    pub mode: u32,
    pub size: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl Stamp {
    pub fn new(metadata: &Metadata) -> Self {
        Self {
            id: (metadata.dev(), metadata.ino()),
            mode: metadata.mode(),
            size: metadata.len(),
            modified: (metadata.mtime(), metadata.mtime_nsec()),
            changed: (metadata.ctime(), metadata.ctime_nsec()),
        }
    }

    pub fn read(path: &Path) -> Result<Self, String> {
        let metadata = path.symlink_metadata().map_err(describe_error)?;
        Ok(Self::new(&metadata))
    }

    pub fn check(&self, path: &Path, renamed: bool) -> Result<(), String> {
        let mut actual = Self::read(path)?;
        if renamed {
            // rename altera o ctime da raiz, mas não o conteúdo nem a identidade.
            actual.changed = self.changed;
        }
        if actual == *self {
            Ok(())
        } else {
            Err(crate::localized!(
                "O item mudou durante a transferência: {}",
                "Item changed during transfer: {}",
                path.display()
            ))
        }
    }
}

pub(super) enum Kind {
    Directory,
    File,
    Link(PathBuf),
}

pub(super) struct Item {
    pub relative: PathBuf,
    pub kind: Kind,
    pub stamp: Stamp,
}

impl Item {
    pub fn path(&self, root: &Path) -> PathBuf {
        // Um separador depois de um link faria o kernel seguir o destino.
        if self.relative.as_os_str().is_empty() {
            root.to_owned()
        } else {
            root.join(&self.relative)
        }
    }
}

pub(super) struct Tree {
    pub items: Vec<Item>,
    pub bytes: u64,
}

impl Tree {
    pub fn scan(root: &Path, callback: &mut Callback<'_>) -> Result<Self, String> {
        let mut items = Vec::new();
        let mut bytes = 0u64;
        let mut visited = HashSet::new();
        let mut pending = vec![root.to_owned()];
        while let Some(path) = pending.pop() {
            if items.len().is_multiple_of(128) {
                checkpoint(callback)?;
            }
            let metadata = path.symlink_metadata().map_err(describe_error)?;
            let stamp = Stamp::new(&metadata);
            let kind = if metadata.is_symlink() {
                Kind::Link(fs::read_link(&path).map_err(describe_error)?)
            } else if metadata.is_file() {
                bytes = bytes
                    .checked_add(stamp.size)
                    .ok_or(tr("Volume de dados muito grande."))?;
                Kind::File
            } else if metadata.is_dir() {
                if !visited.insert(stamp.id) {
                    return Err(crate::localized!(
                        "Montagem repetida na pasta: {}",
                        "Repeated mount in folder: {}",
                        path.display()
                    ));
                }
                for (index, child) in fs::read_dir(&path).map_err(describe_error)?.enumerate() {
                    if index > 0 && index.is_multiple_of(128) {
                        checkpoint(callback)?;
                    }
                    pending.push(child.map_err(describe_error)?.path());
                }
                Kind::Directory
            } else {
                return Err(crate::localized!(
                    "Arquivo especial não suportado: {}",
                    "Unsupported special file: {}",
                    path.display()
                ));
            };
            let relative = path
                .strip_prefix(root)
                .map_err(|error| error.to_string())?
                .to_owned();
            items.push(Item {
                relative,
                kind,
                stamp,
            });
        }
        Ok(Self { items, bytes })
    }
}

fn checkpoint(callback: &mut Callback<'_>) -> Result<(), String> {
    callback(Progress {
        bytes: 0,
        total: 0,
        stage: Stage::Scanning,
    })
}
