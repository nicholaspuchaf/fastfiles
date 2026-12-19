//! Ordem de publicação: copiar em área privada, comparar, sincronizar e só
//! então renomear. Até esse último passo, cancelar não expõe item parcial.
//! O movimento entre discos publica primeiro e trata a origem separadamente.

use super::snapshot::{Item, Kind, Stamp, Tree};
use super::staging::Staging;
use super::{describe_error, exists, rename, sync_parent, Callback, Progress, Stage};
use crate::locale::tr;
use std::collections::HashMap;
use std::fs::{self, File, Permissions};
use std::io::{Read, Write};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;

const BLOCK_SIZE: usize = 512 * 1024;

pub(super) fn copy(
    source: &Path,
    target: &Path,
    moving: bool,
    callback: &mut Callback<'_>,
) -> Result<(), String> {
    if exists(target)? {
        return Err(tr("Já existe um item com esse nome.").into());
    }
    let parent = target.parent().ok_or(tr("Destino inválido."))?;
    let original_metadata = source.symlink_metadata().map_err(describe_error)?;
    if original_metadata.is_dir() {
        let original = source.canonicalize().map_err(describe_error)?;
        if parent
            .canonicalize()
            .map_err(describe_error)?
            .starts_with(original)
        {
            return Err(tr("A pasta de destino está dentro da origem.").into());
        }
    }

    let tree = Tree::scan(source, callback)?;
    Stamp::new(&original_metadata).check(source, false)?;
    if moving {
        ensure_removable(&tree, source)?;
    }
    let staging = Staging::new(parent)?;
    let temporary = staging.item();
    let mut progress = Progress {
        bytes: 0,
        total: tree.bytes,
        stage: Stage::Staging(staging.path().to_owned()),
    };
    callback(progress.clone())?;
    progress.stage = Stage::Copying;
    callback(progress.clone())?;
    write_tree(&tree, source, &temporary, &mut progress, callback)?;

    progress.stage = Stage::Verifying;
    callback(progress.clone())?;
    let mut protected = ProtectedDirectories::default();
    let mut stamps = verify_tree(
        &tree,
        source,
        &temporary,
        &progress,
        callback,
        &mut protected,
    )?;
    progress.stage = Stage::Publishing;
    callback(progress.clone())?;
    staging.check()?;
    check_both(&tree, &stamps, source, &temporary)?;
    // Ao mover uma pasta entre pais, Linux exige escrita para atualizar "..".
    // A raiz é a última pasta verificada. Seu descritor permanece válido após rename.
    let read_only_root = if original_metadata.is_dir() && stamps[0].mode & 0o200 == 0 {
        let folder = protected
            .0
            .pop()
            .ok_or(tr("Pasta protegida indisponível."))?;
        folder
            .set_permissions(Permissions::from_mode(0o700))
            .map_err(describe_error)?;
        Some(folder)
    } else {
        None
    };
    rename(&temporary, target).map_err(describe_error)?;
    protected.0.clear();
    if let Some(folder) = read_only_root {
        folder
            .set_permissions(Permissions::from_mode(stamps[0].mode & 0o777))
            .map_err(describe_error)?;
        folder.sync_all().map_err(describe_error)?;
    }
    sync_parent(target)?;
    if moving {
        // Registrar o ctime após rename detecta alterações posteriores,
        // mesmo se outro processo restaurar a data de modificação.
        stamps[0].check(target, true)?;
        stamps[0] = Stamp::read(target)?;
        progress.stage = Stage::Published;
        callback(progress.clone())?;
        remove_source(&tree, &stamps, source, target, progress, callback)?;
    }
    Ok(())
}

// Evitar a retirada parcial quando uma subpasta não permite excluir filhos.
fn ensure_removable(tree: &Tree, source: &Path) -> Result<(), String> {
    use rustix::fs::{accessat, Access, AtFlags, CWD};
    for item in &tree.items {
        if matches!(item.kind, Kind::Directory) {
            let path = item.path(source);
            accessat(
                CWD,
                &path,
                Access::WRITE_OK | Access::EXEC_OK,
                AtFlags::EACCESS,
            )
            .map_err(|error| {
                crate::localized!(
                    "Sem acesso para esvaziar {}: {error}",
                    "Cannot empty {}: {error}",
                    path.display()
                )
            })?;
        }
    }
    Ok(())
}

fn read_file(path: &Path) -> Result<File, String> {
    use rustix::fs::{open, Mode, OFlags};
    // Uma troca por link ou FIFO durante a leitura não deve redirecionar
    // o fluxo nem deixar o trabalhador bloqueado.
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let file = File::from(
        open(path, flags, Mode::empty())
            .map_err(std::io::Error::from)
            .map_err(describe_error)?,
    );
    if !file.metadata().map_err(describe_error)?.is_file() {
        return Err(crate::localized!(
            "Arquivo inválido: {}",
            "Invalid file: {}",
            path.display()
        ));
    }
    Ok(file)
}

fn write_tree(
    tree: &Tree,
    source: &Path,
    temporary: &Path,
    progress: &mut Progress,
    callback: &mut Callback<'_>,
) -> Result<(), String> {
    let mut buffer = vec![0; BLOCK_SIZE];
    let mut files = HashMap::new();
    for (index, item) in tree.items.iter().enumerate() {
        let original = item.path(source);
        let output = item.path(temporary);
        item.stamp.check(&original, false)?;
        match &item.kind {
            Kind::Directory => fs::create_dir(&output).map_err(describe_error)?,
            Kind::Link(path) => symlink(path, &output).map_err(describe_error)?,
            Kind::File => {
                if let Some(existing) = files.get(&item.stamp.id) {
                    fs::hard_link(existing, &output).map_err(describe_error)?;
                    progress.bytes += item.stamp.size;
                } else {
                    let mut input = read_file(&original)?;
                    let mut destination = File::create_new(&output).map_err(describe_error)?;
                    let mut remaining = item.stamp.size;
                    while remaining > 0 {
                        let length = remaining.min(BLOCK_SIZE as u64) as usize;
                        input
                            .read_exact(&mut buffer[..length])
                            .map_err(describe_error)?;
                        destination
                            .write_all(&buffer[..length])
                            .map_err(describe_error)?;
                        progress.bytes += length as u64;
                        remaining -= length as u64;
                        if length == BLOCK_SIZE {
                            callback(progress.clone())?;
                        }
                    }
                    preserve_attributes(item, &original, &destination)?;
                    files.insert(item.stamp.id, output);
                }
            }
        }
        if index.is_multiple_of(64) {
            callback(progress.clone())?;
        }
    }
    callback(progress.clone())
}

fn preserve_attributes(item: &Item, source: &Path, destination: &File) -> Result<(), String> {
    let modified = source
        .symlink_metadata()
        .and_then(|metadata| metadata.modified())
        .map_err(describe_error)?;
    destination.set_modified(modified).map_err(describe_error)?;
    // Nunca conceder privilégios setuid/setgid a um arquivo recriado.
    destination
        .set_permissions(Permissions::from_mode(item.stamp.mode & 0o777))
        .map_err(describe_error)?;
    destination.sync_all().map_err(describe_error)
}

// Em caso de cancelamento, devolver permissão para remover a árvore
// temporária. Os descritores continuam apontando para as pastas que criamos.
#[derive(Default)]
struct ProtectedDirectories(Vec<File>);

impl Drop for ProtectedDirectories {
    fn drop(&mut self) {
        for directory in &self.0 {
            let _ = directory.set_permissions(Permissions::from_mode(0o700));
        }
    }
}

fn verify_tree(
    tree: &Tree,
    source: &Path,
    temporary: &Path,
    progress: &Progress,
    callback: &mut Callback<'_>,
    protected: &mut ProtectedDirectories,
) -> Result<Vec<Stamp>, String> {
    let mut original_bytes = vec![0; BLOCK_SIZE];
    let mut copied_bytes = vec![0; BLOCK_SIZE];
    let mut stamps = Vec::with_capacity(tree.items.len());
    // Diretórios recebem permissões e datas depois de todos os seus filhos.
    for (index, item) in tree.items.iter().rev().enumerate() {
        let original = item.path(source);
        let copy = item.path(temporary);
        item.stamp.check(&original, false)?;
        match &item.kind {
            Kind::Directory => {
                let directory = File::open(&copy).map_err(describe_error)?;
                if item.stamp.mode & 0o700 != 0o700 {
                    protected
                        .0
                        .push(directory.try_clone().map_err(describe_error)?);
                }
                preserve_attributes(item, &original, &directory)?;
            }
            Kind::Link(expected) => {
                if fs::read_link(&copy).map_err(describe_error)? != *expected {
                    return Err(crate::localized!(
                        "Link divergente: {}",
                        "Link mismatch: {}",
                        original.display()
                    ));
                }
            }
            Kind::File => {
                let mut left = read_file(&original)?;
                let mut right = read_file(&copy)?;
                let before = Stamp::read(&copy)?;
                if before.size != item.stamp.size {
                    return Err(crate::localized!(
                        "Tamanho divergente: {}",
                        "Size mismatch: {}",
                        original.display()
                    ));
                }
                let mut remaining = item.stamp.size;
                while remaining > 0 {
                    let length = remaining.min(BLOCK_SIZE as u64) as usize;
                    left.read_exact(&mut original_bytes[..length])
                        .map_err(describe_error)?;
                    right
                        .read_exact(&mut copied_bytes[..length])
                        .map_err(describe_error)?;
                    if original_bytes[..length] != copied_bytes[..length] {
                        return Err(crate::localized!(
                            "Conteúdo divergente: {}",
                            "Content mismatch: {}",
                            original.display()
                        ));
                    }
                    remaining -= length as u64;
                    if length == BLOCK_SIZE {
                        callback(progress.clone())?;
                    }
                }
                before.check(&copy, false)?;
            }
        }
        stamps.push(Stamp::read(&copy)?);
        if index.is_multiple_of(64) {
            callback(progress.clone())?;
        }
    }
    stamps.reverse();
    Ok(stamps)
}

fn check_both(tree: &Tree, stamps: &[Stamp], source: &Path, target: &Path) -> Result<(), String> {
    for (item, stamp) in tree.items.iter().zip(stamps) {
        item.stamp.check(&item.path(source), false)?;
        stamp.check(&item.path(target), false)?;
    }
    Ok(())
}

// A área de retirada nunca pode ser apagada automaticamente: ela contém
// originais. A partir da primeira remoção não há mais pontos de cancelamento.
fn remove_source(
    tree: &Tree,
    stamps: &[Stamp],
    source: &Path,
    target: &Path,
    mut progress: Progress,
    callback: &mut Callback<'_>,
) -> Result<(), String> {
    let parent = source.parent().ok_or(tr("Origem inválida."))?;
    let mut guard = Staging::new(parent)?;
    guard.protect_original();
    progress.stage = Stage::RemovingSource(guard.path().to_owned());
    callback(progress)?;
    check_both(tree, stamps, source, target)?;
    guard.check()?;
    let original = guard.item();
    rename(source, &original).map_err(describe_error)?;
    let removal = sync_parent(&original)
        .and_then(|()| sync_parent(source))
        .and_then(|()| remove_verified(tree, stamps, &original, target));
    if let Err(error) = removal {
        if rename(&original, source).is_err() {
            return Err(crate::localized!(
                "{error} Origem protegida em {}",
                "{error} Original protected at {}",
                guard.path().join("item").display()
            ));
        }
        return Err(crate::localized!(
            "{error} Confira a origem e a cópia já publicada.",
            "{error} Check the original and the published copy."
        ));
    }
    drop(guard);
    sync_parent(source)
}

fn remove_verified(
    tree: &Tree,
    stamps: &[Stamp],
    original: &Path,
    target: &Path,
) -> Result<(), String> {
    tree.items[0].stamp.check(original, true)?;
    let mut removed = std::collections::HashSet::new();
    for (index, (item, stamp)) in tree.items.iter().zip(stamps).enumerate().rev() {
        let path = item.path(original);
        let published = item.path(target);
        // flock é cooperativo. Conferir os dois nomes novamente com os
        // descritores bloqueados e mantê-los abertos até o fim do unlink.
        let _locks = if matches!(item.kind, Kind::File) {
            Some((lock_file(&path)?, lock_file(&published)?))
        } else {
            None
        };
        stamp.check(&published, false)?;
        if matches!(item.kind, Kind::Directory) {
            // A remoção de filhos altera as datas da pasta. Conferir sua
            // identidade e usar rmdir: uma entrada inesperada impede a remoção.
            if Stamp::read(&path)?.id != item.stamp.id {
                return Err(tr("A pasta de origem mudou.").into());
            }
            fs::remove_dir(path).map_err(describe_error)?;
        } else {
            let changed_link_count = !removed.insert(item.stamp.id);
            item.stamp.check(&path, index == 0 || changed_link_count)?;
            fs::remove_file(path).map_err(describe_error)?;
        }
    }
    Ok(())
}

fn lock_file(path: &Path) -> Result<File, String> {
    let file = read_file(path)?;
    file.try_lock().map_err(|error| {
        crate::localized!(
            "Não foi possível bloquear {}: {error}",
            "Could not lock {}: {error}",
            path.display()
        )
    })?;
    Ok(file)
}
