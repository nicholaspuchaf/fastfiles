//! O diário guarda o caminho visível, mas a transferência usa o descritor
//! da pasta reservada. Uma renomeação externa não redireciona a escrita.
//! Só remover recursivamente uma área que ainda é nossa e só contém cópia.

use super::{describe_error, Stamp};
use crate::locale::tr;
use std::fs::{self, File, Permissions};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub(super) struct Staging {
    directory: tempfile::TempDir,
    handle: File,
    contains_original: bool,
}

impl Staging {
    pub fn new(parent: &Path) -> Result<Self, String> {
        let directory = tempfile::Builder::new()
            .prefix(".rustfiles-")
            .permissions(Permissions::from_mode(0o700))
            .tempdir_in(parent)
            .map_err(describe_error)?;
        let handle = File::open(directory.path()).map_err(describe_error)?;
        Ok(Self {
            directory,
            handle,
            contains_original: false,
        })
    }

    pub fn path(&self) -> &Path {
        self.directory.path()
    }

    pub fn item(&self) -> PathBuf {
        PathBuf::from(format!("/proc/self/fd/{}/item", self.handle.as_raw_fd()))
    }

    pub fn check(&self) -> Result<(), String> {
        let current = Stamp::read(self.path())?;
        let initial = Stamp::new(&self.handle.metadata().map_err(describe_error)?);
        if current.id != initial.id {
            return Err(tr("A pasta temporária foi substituída.").into());
        }
        Ok(())
    }

    pub fn protect_original(&mut self) {
        self.contains_original = true;
        self.directory.disable_cleanup(true);
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        if self.check().is_err() {
            self.directory.disable_cleanup(true);
        } else if self.contains_original {
            // rmdir só funciona após remover ou restaurar o original.
            let _ = fs::remove_dir(self.path());
        }
    }
}
