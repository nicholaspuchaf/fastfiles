//! Operações NTFS. A publicação é uma única renomeação no volume de destino.
//! Não seguir junções nem apagar originais em movimentos entre volumes.
use super::{describe_error, Callback, Progress, Stage};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::Path,
};
use windows_sys::Win32::Storage::FileSystem::*;

#[derive(Debug, PartialEq, Eq, Clone, serde::Serialize, serde::Deserialize)]
pub struct Stamp {
    pub id: (u64, u64),
    size: u64,
    modified: u64,
    attributes: u32,
}

impl Stamp {
    pub fn read(path: &Path) -> Result<Self, String> {
        let file = OpenOptions::new()
            .access_mode(0)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .map_err(describe_error)?;
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: o arquivo aberto mantém o handle vivo e info é gravável.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
            return Err(describe_error(io::Error::last_os_error()));
        }
        let combine = |hi: u32, lo: u32| (u64::from(hi) << 32) | u64::from(lo);
        Ok(Self {
            id: (
                u64::from(info.dwVolumeSerialNumber),
                combine(info.nFileIndexHigh, info.nFileIndexLow),
            ),
            size: combine(info.nFileSizeHigh, info.nFileSizeLow),
            modified: combine(
                info.ftLastWriteTime.dwHighDateTime,
                info.ftLastWriteTime.dwLowDateTime,
            ),
            attributes: info.dwFileAttributes,
        })
    }
    pub fn check(&self, path: &Path, _renamed: bool) -> Result<(), String> {
        if *self == Self::read(path)? {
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

pub(crate) fn rename(source: &Path, target: &Path) -> io::Result<()> {
    fn wide(path: &Path) -> io::Result<Vec<u16>> {
        let mut units: Vec<_> = path.as_os_str().encode_wide().collect();
        if units.contains(&0) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        units.push(0);
        Ok(units)
    }
    let source = wide(source)?;
    let target = wide(target)?;
    // SAFETY: buffers UTF-16 terminados em NUL. Sem REPLACE_EXISTING nem COPY_ALLOWED.
    if unsafe { MoveFileExW(source.as_ptr(), target.as_ptr(), MOVEFILE_WRITE_THROUGH) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

// Windows não permite fsync de pasta pelo mecanismo usado no Linux.
pub(super) fn sync_parent(_: &Path) -> Result<(), String> {
    Ok(())
}

pub(super) fn copy(
    source: &Path,
    target: &Path,
    moving: bool,
    callback: &mut Callback<'_>,
) -> Result<(), String> {
    if moving {
        return Err(crate::localized!(
            "Entre unidades, copie e confira o destino antes de remover a origem.",
            "Across drives, copy and verify the destination before removing the source."
        ));
    }
    let parent = target
        .parent()
        .ok_or(crate::locale::tr("Destino inválido."))?;
    let mut progress = Progress {
        bytes: 0,
        total: 0,
        stage: Stage::Scanning,
    };
    let mut pending = vec![source.to_owned()];
    let mut items = Vec::new();
    while let Some(path) = pending.pop() {
        callback(progress.clone())?;
        let stamp = Stamp::read(&path)?;
        if stamp.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(crate::localized!(
                "Cópia de links e junções indisponível.",
                "Copying links and junctions is unavailable."
            ));
        }
        if stamp.attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            for child in fs::read_dir(&path).map_err(describe_error)? {
                pending.push(child.map_err(describe_error)?.path());
            }
        } else {
            progress.total = progress.total.saturating_add(stamp.size)
        }
        items.push((path, stamp));
    }
    let temp = tempfile::Builder::new()
        .prefix(".rustfiles-")
        .tempdir_in(parent)
        .map_err(describe_error)?;
    let root = temp.path().join("item");
    progress.stage = Stage::Staging(temp.path().to_owned());
    callback(progress.clone())?;
    let mut buffer = vec![0u8; 512 * 1024];
    let mut check = vec![0u8; buffer.len()];
    for (path, stamp) in &items {
        stamp.check(path, false)?;
        let relative = path.strip_prefix(source).map_err(|e| e.to_string())?;
        let dest = if relative.as_os_str().is_empty() {
            root.clone()
        } else {
            root.join(relative)
        };
        progress.stage = Stage::Copying;
        callback(progress.clone())?;
        if stamp.attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            fs::create_dir(dest).map_err(describe_error)?;
            continue;
        }
        let mut input = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .map_err(describe_error)?;
        let mut output = File::create_new(&dest).map_err(describe_error)?;
        loop {
            let n = input.read(&mut buffer).map_err(describe_error)?;
            if n == 0 {
                break;
            }
            output.write_all(&buffer[..n]).map_err(describe_error)?;
            progress.bytes += n as u64;
            callback(progress.clone())?;
        }
        output.sync_all().map_err(describe_error)?;
        drop(output);
        progress.stage = Stage::Verifying;
        io::Seek::rewind(&mut input).map_err(describe_error)?;
        let mut saved = File::open(dest).map_err(describe_error)?;
        loop {
            callback(progress.clone())?;
            let n = input.read(&mut buffer).map_err(describe_error)?;
            if n == 0 {
                break;
            }
            saved.read_exact(&mut check[..n]).map_err(describe_error)?;
            if buffer[..n] != check[..n] {
                return Err(crate::localized!(
                    "Falha de verificação.",
                    "Verification failed."
                ));
            }
        }
    }
    progress.stage = Stage::Publishing;
    callback(progress)?;
    for (path, stamp) in items {
        stamp.check(&path, false)?
    }
    rename(&root, target).map_err(describe_error)
}
