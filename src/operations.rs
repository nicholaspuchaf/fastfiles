//! Motor síncrono de operações. A fila o executa fora da interface.
//!
//! A consulta de conflito serve à interface. Só a criação exclusiva e o
//! rename com NOREPLACE garantem que um concorrente nunca será sobrescrito.
//! O caminho de origem é sempre tratado como item, inclusive se for um link.

#[cfg(unix)]
mod snapshot;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as transfer;
#[cfg(windows)]
pub(crate) use windows::rename;
#[cfg(windows)]
use windows::sync_parent;
#[cfg(windows)]
pub use windows::Stamp;
#[cfg(unix)]
mod staging;
use crate::locale::tr;
#[cfg(unix)]
pub use snapshot::Stamp;
#[cfg(all(test, unix))]
mod tests;
#[cfg(unix)]
mod transfer;

#[cfg(unix)]
use rustix::fs::{renameat_with, RenameFlags, CWD};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Operation {
    Create(#[serde(with = "crate::encoded_path")] PathBuf),
    NewFile(#[serde(with = "crate::encoded_path")] PathBuf),
    Duplicate(#[serde(with = "crate::encoded_path")] PathBuf),
    Rename(
        #[serde(with = "crate::encoded_path")] PathBuf,
        #[serde(with = "crate::encoded_path")] PathBuf,
    ),
    Copy(
        #[serde(with = "crate::encoded_path")] PathBuf,
        #[serde(with = "crate::encoded_path")] PathBuf,
    ),
    Move(
        #[serde(with = "crate::encoded_path")] PathBuf,
        #[serde(with = "crate::encoded_path")] PathBuf,
    ),
    Trash(#[serde(with = "crate::encoded_path")] PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    Scanning,
    /// Diretório privado no destino. O conteúdo incompleto fica em "item".
    Staging(PathBuf),
    Copying,
    Verifying,
    Publishing,
    /// Somente em movimento entre volumes. O destino já existe e a origem continua intacta.
    Published,
    /// Registrar o diretório antes de retirar a origem. Se existir "item"
    /// após uma interrupção, ele é o ORIGINAL e deve ser recuperado.
    RemovingSource(PathBuf),
}

#[derive(Clone, Debug)]
pub struct Progress {
    /// Bytes lógicos copiados, sem contar as releituras de verificação.
    /// Em Verifying e Publishing, bytes == total. Só Ok(()) conclui a operação.
    pub bytes: u64,
    /// Zero durante a varredura e em operações sem transferência de dados.
    pub total: u64,
    pub stage: Stage,
}

type Callback<'a> = dyn FnMut(Progress) -> Result<(), String> + 'a;

impl Operation {
    pub fn run(self) -> Result<(), String> {
        self.execute(|_| Ok(()))
    }

    /// O callback pode bloquear para pausar ou retornar Err para cancelar.
    /// Depois de Published, cancelar conserva as duas cópias.
    pub fn execute(
        &self,
        mut callback: impl FnMut(Progress) -> Result<(), String>,
    ) -> Result<(), String> {
        let publishing = Progress {
            bytes: 0,
            total: 0,
            stage: Stage::Publishing,
        };
        match self {
            Self::Duplicate(source) => {
                let target = keep_both(source, source)?;
                transfer::copy(source, &target, false, &mut callback)
            }
            Self::Copy(source, target) => transfer::copy(source, target, false, &mut callback),
            Self::Create(path) => {
                callback(publishing)?;
                fs::create_dir(path).map_err(describe_error)?;
                sync_parent(path)
            }
            Self::NewFile(path) => {
                callback(publishing)?;
                fs::File::create_new(path)
                    .and_then(|file| file.sync_all())
                    .map_err(describe_error)?;
                sync_parent(path)
            }
            Self::Rename(source, target) | Self::Move(source, target) => {
                let moving = matches!(self, Self::Move(..));
                let original = Stamp::read(source)?;
                #[cfg(unix)]
                let parent = target.parent().ok_or(tr("Destino inválido."))?;
                #[cfg(unix)]
                if moving && fs::metadata(parent).map_err(describe_error)?.dev() != original.id.0 {
                    return transfer::copy(source, target, true, &mut callback);
                }
                callback(publishing)?;
                original.check(source, false)?;
                match rename(source, target) {
                    // Duas montagens no mesmo dispositivo podem produzir EXDEV.
                    Err(error) if moving && error.kind() == io::ErrorKind::CrossesDevices => {
                        transfer::copy(source, target, true, &mut callback)
                    }
                    Err(error) => Err(describe_error(error)),
                    Ok(()) => {
                        sync_parent(target)?;
                        if source.parent() != target.parent() {
                            sync_parent(source)?;
                        }
                        Ok(())
                    }
                }
            }
            Self::Trash(path) => {
                callback(publishing)?;
                let output = Command::new("gio")
                    .args(["trash", "--"])
                    .arg(path)
                    .output()
                    .map_err(describe_error)?;
                if output.status.success() {
                    Ok(())
                } else {
                    Err(format!(
                        "{} ({})",
                        String::from_utf8_lossy(&output.stderr).trim(),
                        output.status
                    ))
                }
            }
        }
    }
}

fn describe_error(error: io::Error) -> String {
    match error.kind() {
        io::ErrorKind::AlreadyExists => tr("Já existe um item com esse nome.").into(),
        io::ErrorKind::CrossesDevices => tr("Para transferir entre discos, use Mover.").into(),
        _ => error.to_string(),
    }
}

#[cfg(unix)]
fn sync_parent(path: &Path) -> Result<(), String> {
    let parent = path.parent().ok_or(tr("Caminho inválido."))?;
    fs::File::open(parent)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| {
            crate::localized!(
                "A alteração foi aplicada, mas a sincronização de {} falhou: {error}",
                "Change applied but sync of {} failed: {error}",
                parent.display()
            )
        })
}

#[cfg(unix)]
pub(crate) fn rename(source: &Path, target: &Path) -> io::Result<()> {
    renameat_with(CWD, source, CWD, target, RenameFlags::NOREPLACE).map_err(Into::into)
}

/// Um link sem destino também ocupa seu nome.
pub fn exists(path: &Path) -> Result<bool, String> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(describe_error(error)),
    }
}

/// Sugere um nome livre, preservando a extensão e os bytes originais do nome.
pub fn keep_both(source: &Path, target: &Path) -> Result<PathBuf, String> {
    let directory = source.symlink_metadata().map_err(describe_error)?.is_dir();
    let stem = if directory {
        target.file_name()
    } else {
        target.file_stem()
    }
    .ok_or(tr("Destino inválido."))?;
    for number in 1..=10000 {
        let mut name = stem.to_owned();
        name.push(" (cópia");
        if number > 1 {
            name.push(format!(" {number}"));
        }
        name.push(")");
        if !directory {
            if let Some(extension) = target.extension() {
                name.push(".");
                name.push(extension);
            }
        }
        let candidate = target.with_file_name(name);
        if !exists(&candidate)? {
            return Ok(candidate);
        }
    }
    Err(tr("Não há nome livre para duplicar.").into())
}
