use super::*;
use std::io::{BufWriter, Read};
use zip::{write::SimpleFileOptions, AesMode, ZipWriter};

use libarchive_oxide::{
    libarchive_oxide_core::{ArchivePath, EntryKind, EntryMetadata, FilterId, FormatId, Limits},
    ArchiveWriter, SeekArchiveWriter,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Zip,
    SevenZip,
    Rar,
    Tar,
    TarGz,
    TarZst,
    Iso,
}

impl Format {
    pub const ALL: [Self; 7] = [
        Self::Zip,
        Self::SevenZip,
        Self::Rar,
        Self::Tar,
        Self::TarGz,
        Self::TarZst,
        Self::Iso,
    ];
    pub fn extension(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::SevenZip => "7z",
            Self::Rar => "rar",
            Self::Tar => "tar",
            Self::TarGz => "tar.gz",
            Self::TarZst => "tar.zst",
            Self::Iso => "iso",
        }
    }
}

pub fn compress(
    paths: &[PathBuf],
    dest: &Path,
    password: &str,
    progress: impl Fn(u8),
) -> Result<PathBuf> {
    compress_as(Format::Zip, paths, dest, password, progress)
}

pub fn compress_as(
    format: Format,
    paths: &[PathBuf],
    dest: &Path,
    password: &str,
    progress: impl Fn(u8),
) -> Result<PathBuf> {
    let first = paths.first().ok_or(tr("Selecione um item."))?;
    let mut name = first.file_name().ok_or(tr(UNSAFE))?.to_owned();
    if format != Format::Zip && !password.is_empty() {
        return Err(tr("Senha disponível somente para ZIP.").into());
    }
    name.push(".");
    name.push(format.extension());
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
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let stage = builder.prefix(".rustfiles-").tempdir_in(dest)?;
    let output = stage.path().join(format!("archive.{}", format.extension()));
    let mut writer = Writer::new(format, &output)?;
    let mut done = 0u64;
    let mut buffer = vec![0; 128 * 1024];
    for (path, name, meta) in entries {
        if let Writer::Rar(rar) = &mut writer {
            if meta.is_dir() {
                rar.add_directory_as(&path, name.trim_end_matches('/'))?
            } else {
                rar.add_path_as(&path, &name)?;
                done += meta.len();
                progress((done * 99 / total.max(1)) as u8);
            }
            continue;
        }
        writer.start(&name, &meta, password)?;
        if !meta.is_dir() {
            let mut input = File::open(path)?.take(meta.len());
            while input.limit() > 0 {
                let n = input.read(&mut buffer)?;
                if n == 0 {
                    return Err(tr("Tamanho inválido.").into());
                }
                writer.write(&buffer[..n])?;
                done += n as u64;
                progress((done * 99 / total) as u8);
            }
        }
        writer.end()?;
    }
    writer.finish()?;
    File::options().write(true).open(&output)?.sync_all()?;
    verify(&output, password)?;
    crate::operations::rename(&output, &target)?;
    progress(100);
    Ok(target)
}

// Os formatos compartilham percurso, limites, validação e publicação. RAR
// lê o arquivo pelo caminho. Os demais recebem blocos de tamanho limitado.
type Sink = BufWriter<File>;
enum Writer {
    Zip(Box<ZipWriter<Sink>>),
    Rar(Box<rar_rs::ArchiveWriter>),
    Stream(Box<ArchiveWriter<Sink>>),
    Indexed(Box<SeekArchiveWriter<Sink>>),
}

impl Writer {
    fn new(format: Format, path: &Path) -> Result<Self> {
        if format == Format::Rar {
            return Ok(Self::Rar(Box::new(rar_rs::ArchiveWriter::create(path)?)));
        }
        let sink = BufWriter::new(File::create_new(path)?);
        let limits = Limits::default();
        Ok(match format {
            Format::Zip => Self::Zip(Box::new(ZipWriter::new(sink))),
            Format::SevenZip | Format::Iso => {
                let id = if format == Format::Iso {
                    FormatId::Iso9660
                } else {
                    FormatId::SevenZip
                };
                Self::Indexed(Box::new(SeekArchiveWriter::with_format(sink, id, limits)?))
            }
            _ => {
                let filter = match format {
                    Format::TarGz => Some(FilterId::Gzip),
                    Format::TarZst => Some(FilterId::Zstd),
                    _ => None,
                };
                Self::Stream(Box::new(ArchiveWriter::with_filter(
                    sink,
                    FormatId::Tar,
                    filter,
                    limits,
                )?))
            }
        })
    }
    fn start(&mut self, name: &str, meta: &fs::Metadata, password: &str) -> Result<()> {
        let dir = meta.is_dir();
        let kind = if dir { EntryKind::Dir } else { EntryKind::File };
        let entry =
            EntryMetadata::builder(kind, ArchivePath::from_utf8(name.trim_end_matches('/')))
                .size(Some(if dir { 0 } else { meta.len() }))
                .build();
        match self {
            Self::Zip(writer) => {
                let mut options =
                    SimpleFileOptions::default().large_file(meta.len() >= u32::MAX as u64);
                if dir {
                    writer.add_directory(name, options)?
                } else {
                    if !password.is_empty() {
                        options = options.with_aes_encryption(AesMode::Aes256, password)
                    }
                    writer.start_file(name, options)?;
                }
            }
            Self::Stream(writer) => writer.start_entry(&entry)?,
            Self::Indexed(writer) => writer.start_entry(&entry)?,
            Self::Rar(_) => unreachable!(),
        }
        Ok(())
    }
    fn write(&mut self, data: &[u8]) -> Result<()> {
        match self {
            Self::Zip(writer) => writer.write_all(data)?,
            Self::Stream(writer) => writer.write_data(data)?,
            Self::Indexed(writer) => writer.write_data(data)?,
            Self::Rar(_) => unreachable!(),
        }
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        match self {
            Self::Stream(writer) => writer.end_entry()?,
            Self::Indexed(writer) => writer.end_entry()?,
            _ => {}
        }
        Ok(())
    }
    fn finish(self) -> Result<()> {
        match self {
            Self::Zip(writer) => writer.finish()?.flush()?,
            Self::Stream(writer) => writer.finish()?.flush()?,
            Self::Indexed(writer) => writer.finish()?.flush()?,
            Self::Rar(writer) => {
                writer.finish()?;
            }
        }
        Ok(())
    }
}
