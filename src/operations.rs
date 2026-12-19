use rustix::fs::{renameat_with, RenameFlags, CWD};
use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

pub enum Operation {
    Create(PathBuf),
    Rename(PathBuf, PathBuf),
    Copy(PathBuf, PathBuf),
    Move(PathBuf, PathBuf),
    Trash(PathBuf),
}

impl Operation {
    pub fn run(self) -> Result<(), String> {
        match self {
            Self::Create(path) => fs::create_dir(path).map_err(describe_error),
            Self::Rename(source, target) | Self::Move(source, target) => {
                rename_without_overwrite(&source, &target)
            }
            Self::Copy(source, target) => copy(&source, &target),
            Self::Trash(path) => run_command(Command::new("gio").args(["trash", "--"]).arg(path)),
        }
    }
}

fn describe_error(error: io::Error) -> String {
    match error.kind() {
        io::ErrorKind::AlreadyExists => "Já existe um item com esse nome.".into(),
        io::ErrorKind::CrossesDevices => {
            "Para mover entre discos, copie e confira os arquivos primeiro.".into()
        }
        _ => error.to_string(),
    }
}

fn run_command(command: &mut Command) -> Result<(), String> {
    let output = command.output().map_err(describe_error)?;
    if output.status.success() {
        return Ok(());
    }
    let message = String::from_utf8_lossy(&output.stderr);
    Err(format!("{} ({})", message.trim(), output.status))
}

fn rename_without_overwrite(source: &Path, target: &Path) -> Result<(), String> {
    // O próprio sistema verifica o conflito no instante da renomeação.
    renameat_with(CWD, source, CWD, target, RenameFlags::NOREPLACE)
        .map_err(|error| describe_error(error.into()))
}

fn private_directory(parent: &Path) -> Result<PathBuf, String> {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let path = parent.join(format!(".rustfiles-{}-{id}", std::process::id()));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&path)
        .map_err(describe_error)?;
    Ok(path)
}

fn copy(source: &Path, target: &Path) -> Result<(), String> {
    if target.symlink_metadata().is_ok() {
        return Err("Já existe um item com esse nome.".into());
    }
    let parent = target.parent().ok_or("Destino inválido.")?;
    let metadata = source.symlink_metadata().map_err(describe_error)?;
    if metadata.is_dir() {
        let original = source.canonicalize().map_err(describe_error)?;
        if parent
            .canonicalize()
            .map_err(describe_error)?
            .starts_with(original)
        {
            return Err("A pasta de destino está dentro da origem.".into());
        }
    }

    // Copiar ao lado do destino permite publicar a cópia completa de uma só vez.
    // -R inclui subpastas e -P preserva links sem seguir seus destinos.
    let staging = private_directory(parent)?;
    let temporary = staging.join("item");
    let result = run_command(
        Command::new("cp")
            .args(["-RP", "--"])
            .arg(source)
            .arg(&temporary),
    )
    .and_then(|()| rename_without_overwrite(&temporary, target));
    let cleanup = if result.is_ok() {
        fs::remove_dir(&staging)
    } else {
        fs::remove_dir_all(&staging)
    };
    if let Err(error) = cleanup {
        return Err(format!(
            "{} Não foi possível limpar {}: {error}",
            result.err().unwrap_or_else(|| "Cópia concluída.".into()),
            staging.display()
        ));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn conflicts_leave_both_files_intact() {
        let root = private_directory(&std::env::temp_dir()).unwrap();
        let source = root.join("a");
        let target = root.join("b");
        fs::write(&source, "A").unwrap();
        fs::write(&target, "B").unwrap();
        for operation in [Operation::Copy, Operation::Rename, Operation::Move] {
            assert!(operation(source.clone(), target.clone()).run().is_err());
            assert_eq!(fs::read(&source).unwrap(), b"A");
            assert_eq!(fs::read(&target).unwrap(), b"B");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn folder_copy_preserves_links_and_rejects_recursion() {
        let root = private_directory(&std::env::temp_dir()).unwrap();
        let source = root.join("original");
        let target = root.join("copy");
        Operation::Create(source.clone()).run().unwrap();
        fs::write(source.join("file"), "data").unwrap();
        symlink(".", source.join("loop")).unwrap();
        let nested = source.join("loop/nested");
        assert!(Operation::Copy(source.clone(), nested).run().is_err());
        Operation::Copy(source, target.clone()).run().unwrap();
        assert_eq!(fs::read(target.join("file")).unwrap(), b"data");
        assert_eq!(fs::read_link(target.join("loop")).unwrap(), Path::new("."));
        fs::remove_dir_all(root).unwrap();
    }
}
