use super::*;
use libarchive_oxide::{
    libarchive_oxide_core::EntryKind, ArchiveReader, ReaderEvent, SeekArchiveReader,
};
use std::io::{BufReader, Read};

pub(super) fn read(path: &Path, password: &str, scan: &mut Scan) -> Result<()> {
    let file = BufReader::new(File::open(path)?);
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    match ext.as_str() {
        "zip" => {
            let mut zip = zip::ZipArchive::new(file)?;
            for i in 0..zip.len() {
                let entry = zip.by_index_data(i)?;
                if entry.is_symlink()
                    || !matches!(
                        entry.unix_mode().unwrap_or_default() & 0o170000,
                        0 | 0o100000 | 0o040000
                    )
                {
                    return Err(tr(UNSAFE).into());
                }
                let size = entry.size();
                scan.encrypted |= entry.encrypted();
                if let Some(mut out) = scan.begin(&entry.name()?, entry.is_dir(), size)? {
                    let input = zip
                        .by_index_decrypt(i, password.as_bytes())
                        .map_err(|error| match error {
                            zip::result::ZipError::InvalidPassword => {
                                tr("Senha incorreta.").to_owned()
                            }
                            other => other.to_string(),
                        })?;
                    if io::copy(&mut input.take(size + 1), &mut out)? != size {
                        return Err(tr("Tamanho inválido.").into());
                    }
                }
            }
        }
        "rar" => {
            let mut rar = rar_reader::Archive::new(file)?;
            for i in 0..rar.entries().len() {
                let entry = &rar.entries()[i];
                if !entry.is_dir() && !entry.is_file() {
                    return Err(tr(UNSAFE).into());
                }
                if let Some(mut out) = scan.begin(&entry.name, entry.is_dir(), entry.size)? {
                    rar.extract(i, &mut out)?;
                }
            }
        }
        _ => {
            // ISO e 7Z usam o índice. TAR comprimido é um fluxo sequencial.
            let mut input = if matches!(ext.as_str(), "iso" | "7z") {
                Stream::Indexed(Box::new(SeekArchiveReader::new(file)?))
            } else {
                Stream::Tar(Box::new(ArchiveReader::new(file)))
            };
            let mut output = None;
            let mut remaining = 0;
            loop {
                let event = match &mut input {
                    Stream::Indexed(reader) => reader.next_event()?,
                    Stream::Tar(reader) => reader.next_event()?,
                };
                match event {
                    ReaderEvent::Entry(entry) => {
                        let dir = match entry.kind() {
                            EntryKind::File => false,
                            EntryKind::Dir => true,
                            _ => return Err(tr(UNSAFE).into()),
                        };
                        remaining = entry.size().unwrap_or(0);
                        output = scan.begin(
                            std::str::from_utf8(entry.path().as_bytes())?,
                            dir,
                            remaining,
                        )?;
                        if output.is_none() {
                            if let Stream::Indexed(reader) = &mut input {
                                reader.skip_entry()?
                            }
                        }
                    }
                    ReaderEvent::Data(data) => {
                        if let Some(out) = &mut output {
                            remaining =
                                remaining.checked_sub(data.len() as u64).ok_or(tr(LIMIT))?;
                            out.write_all(data)?;
                        }
                    }
                    ReaderEvent::EndEntry => {
                        if output.take().is_some() && remaining != 0 {
                            return Err(tr("Tamanho inválido.").into());
                        }
                    }
                    ReaderEvent::Done => break,
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

enum Stream {
    Indexed(Box<SeekArchiveReader<BufReader<File>>>),
    Tar(Box<ArchiveReader<BufReader<File>>>),
}
