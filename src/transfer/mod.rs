//! Coordenação de um lote. Cada item confirmado gera sua própria operação
//! inversa. Ao desfazer uma cópia, ela vai para a lixeira e pode ser refeita
//! mesmo que o arquivo de origem tenha sido alterado ou removido.
mod control;
mod journal;
mod trash;
mod worker;

use crate::locale::tr;
pub use control::{Choice, Conflict, Control, Status};
pub use journal::Recovery;
pub use trash::{Trash, TrashEntry};

use crate::operations::{Operation, Stamp};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

fn private_dir(path: &Path) -> Result<(), String> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder
        .recursive(true)
        .create(path)
        .map_err(|e| e.to_string())?;
    if !path.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
        return Err(crate::localized!(
            "Diretório de dados inválido · {}",
            "Invalid data folder · {}",
            path.display()
        ));
    }
    Ok(())
}

impl Operation {
    pub fn source(&self) -> &Path {
        match self {
            Self::NewFile(path)
            | Self::Create(path)
            | Self::Trash(path)
            | Self::Duplicate(path)
            | Self::Copy(path, _)
            | Self::Move(path, _)
            | Self::Rename(path, _) => path,
        }
    }

    pub fn target(&self) -> Option<&Path> {
        match self {
            Self::NewFile(path)
            | Self::Create(path)
            | Self::Copy(_, path)
            | Self::Move(_, path)
            | Self::Rename(_, path) => Some(path),
            Self::Trash(_) | Self::Duplicate(_) => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Create(_) => tr("Nova pasta"),
            Self::NewFile(_) => tr("Novo arquivo"),
            Self::Trash(_) => tr("Enviar à lixeira"),
            Self::Duplicate(_) => tr("Duplicar"),
            Self::Copy(..) => tr("Copiar"),
            Self::Move(..) => tr("Mover"),
            Self::Rename(..) => tr("Renomear"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Request {
    pub operation: Operation,
    expected: Option<Stamp>,
    restore: Option<TrashEntry>,
}

impl From<Operation> for Request {
    fn from(operation: Operation) -> Self {
        Self {
            operation,
            expected: None,
            restore: None,
        }
    }
}

impl Request {
    pub fn restore(entry: TrashEntry) -> Self {
        Self {
            operation: Operation::Move(entry.stored.clone(), entry.original.clone()),
            expected: None,
            restore: Some(entry),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct History {
    pub time: i64,
    pub title: String,
    pub completed: usize,
    pub skipped: usize,
    pub cancelled: usize,
    pub errors: Vec<String>,
    pub details: Vec<String>,
}

impl History {
    pub fn summary(&self) -> String {
        let mut parts = vec![crate::localized!(
            "{} · {} concluído(s)",
            "{} · {} completed",
            self.title,
            self.completed
        )];
        if self.skipped > 0 {
            parts.push(crate::localized!(
                "{} ignorado(s)",
                "{} skipped",
                self.skipped
            ));
        }
        if self.cancelled > 0 {
            parts.push(crate::localized!(
                "{} cancelado(s)",
                "{} canceled",
                self.cancelled
            ));
        }
        if let Some(first) = self.errors.first() {
            parts.push(crate::localized!(
                "{} erro(s) · {first}",
                "{} error(s) · {first}",
                self.errors.len()
            ));
        }
        parts.join(" · ")
    }
}

#[derive(Default)]
pub struct Outcome {
    pub history: History,
    pub inverse: Vec<Request>,
    pub remaining: Vec<Request>,
    pub changed_folders: HashSet<PathBuf>,
    pub relocations: Vec<(PathBuf, PathBuf)>,
}

#[derive(Clone)]
pub struct Store {
    root: PathBuf,
    pub trash: Trash,
}

impl Store {
    pub fn new(root: PathBuf, trash: PathBuf) -> Self {
        Self {
            root,
            trash: Trash::new(trash),
        }
    }

    pub fn system() -> Option<Self> {
        let dirs = directories::BaseDirs::new()?;
        let base = dirs.state_dir().unwrap_or_else(|| dirs.data_local_dir());
        Some(Self::new(
            crate::profile_dir()
                .unwrap_or_else(|| base.join("rustfiles"))
                .join("operations"),
            dirs.data_local_dir().join(if cfg!(windows) {
                "rustfiles/Trash"
            } else {
                "Trash"
            }),
        ))
    }

    pub fn run(&self, requests: Vec<Request>, control: &Control, title: String) -> Outcome {
        let mut result = Outcome::default();
        result.history.title = title;
        result.history.time = chrono::Local::now().timestamp_millis();
        let journal = match journal::Journal::start(self, &requests) {
            Ok(journal) => journal,
            Err(error) => {
                result.history.errors.push(error);
                result.remaining = requests;
                return result;
            }
        };
        worker::process(self, requests, control, journal, &mut result);
        result.inverse.reverse();
        result
    }
}

#[cfg(test)]
mod tests;
