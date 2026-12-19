use super::*;
use std::io::{BufWriter, Read};
use zip::{write::SimpleFileOptions, AesMode, ZipWriter};

pub fn compress(
    paths: &[PathBuf],
    dest: &Path,
    password: &str,
    progress: impl Fn(u8),
) -> Result<PathBuf> {
    let first = paths.first().ok_or(tr("Selecione um item."))?;
    let mut name = first.file_name().ok_or(tr(UNSAFE))?.to_owned();
    name.push(".zip");
    let target = dest.join(name);
    if crate::operations::exists(&target)? {
        return Err(tr("O destino já existe.").into());
    }
    let mut pending = Vec::new();
    for path in paths {
        pending.push((path.clone(), path.parent().ok_or(tr(UNSAFE))?));
    }
    let mut entries = Vec::new();
    let mut total = 0u64;
    let mut names = HashSet::new();
    while let Some((path, base)) = pending.pop() {
        let meta = path.symlink_metadata()?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & 0x400 != 0 {
                return Err(tr(UNSAFE).into());
            }
        }
        let mut name = path
            .strip_prefix(base)?
            .to_str()
            .ok_or(tr(UNSAFE))?
            .to_owned();
        if cfg!(windows) {
            name = name.replace('\\', "/")
        }
        relative(&name)?;
        if !names.insert(name.to_lowercase()) {
            return Err(tr("Nome duplicado.").into());
        }
        if meta.is_dir() {
            name.push('/');
            for child in fs::read_dir(&path)? {
                pending.push((child?.path(), base));
                if pending.len() + entries.len() >= MAX_ENTRIES {
                    return Err(tr(LIMIT).into());
                }
            }
        } else if meta.is_file() {
            total = total.saturating_add(meta.len());
        } else {
            return Err(tr(UNSAFE).into());
        }
        entries.push((path, name, meta));
        if total > MAX_BYTES || entries.len() > MAX_ENTRIES {
            return Err(tr(LIMIT).into());
        }
    }
    let temp = tempfile::Builder::new().suffix(".zip").tempfile_in(dest)?;
    let mut zip = ZipWriter::new(BufWriter::new(temp.as_file()));
    let mut done = 0u64;
    let mut buffer = vec![0; 128 * 1024];
    for (path, name, meta) in entries {
        let mut options = SimpleFileOptions::default().large_file(meta.len() >= u32::MAX as u64);
        if meta.is_dir() {
            zip.add_directory(name, options)?;
            continue;
        }
        if !password.is_empty() {
            options = options.with_aes_encryption(AesMode::Aes256, password)
        }
        zip.start_file(name, options)?;
        let mut input = File::open(path)?.take(meta.len());
        while input.limit() > 0 {
            let n = input.read(&mut buffer)?;
            if n == 0 {
                return Err(tr("Tamanho inválido.").into());
            }
            zip.write_all(&buffer[..n])?;
            done += n as u64;
            progress((done * 99 / total) as u8);
        }
    }
    zip.finish()?.flush()?;
    temp.as_file().sync_all()?;
    verify(temp.path(), password)?;
    temp.persist_noclobber(&target)?;
    progress(100);
    Ok(target)
}
