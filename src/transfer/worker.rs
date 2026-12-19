use super::{journal::Journal, Choice, Control, Outcome, Request, Store, TrashEntry};
use crate::locale::tr;
use crate::operations::{exists, keep_both, Operation, Stage, Stamp};
use std::path::{Path, PathBuf};

pub(super) fn process(
    store: &Store,
    requests: Vec<Request>,
    control: &Control,
    journal: Journal,
    result: &mut Outcome,
) {
    let mut worker = Worker {
        store,
        control,
        journal,
        result,
        index: 0,
    };
    let count = requests.len();
    let mut iter = requests.into_iter();
    while let Some(request) = iter.next() {
        let op = &request.operation;
        control.begin_item(worker.index, count, op.source(), op.target());
        let attempt = control.wait().and_then(|()| worker.apply(&request));
        match attempt {
            Ok(true) => worker.result.history.completed += 1,
            Ok(false) => {
                worker.result.history.skipped += 1;
                worker.result.history.details.push(crate::localized!(
                    "Ignorado · {}",
                    "Skipped · {}",
                    op.source().display()
                ));
                worker.result.remaining.push(request);
            }
            Err(error) => {
                if control.status().cancelled {
                    worker.result.history.cancelled = count - worker.index;
                    worker.result.history.details.push(crate::localized!(
                        "Cancelado · {}",
                        "Canceled · {}",
                        op.source().display()
                    ));
                    worker.result.remaining.push(request);
                    worker.result.remaining.extend(iter);
                    break;
                }
                worker
                    .result
                    .history
                    .errors
                    .push(format!("{} · {error}", op.source().display()));
                worker.result.remaining.push(request);
            }
        }
        worker.index += 1;
        if let Err(error) = worker.journal.next(worker.index) {
            worker.result.history.errors.push(error);
            worker.result.remaining.extend(iter);
            break;
        }
    }
    if let Err(error) = worker.journal.finish(store, &worker.result.history) {
        worker.result.history.errors.push(error);
    }
}

struct Worker<'a> {
    store: &'a Store,
    control: &'a Control,
    journal: Journal,
    result: &'a mut Outcome,
    index: usize,
}

impl Worker<'_> {
    fn apply(&mut self, request: &Request) -> Result<bool, String> {
        let source = request.operation.source();
        if let Some(expected) = &request.expected {
            expected.check(source, true).map_err(|_| {
                tr("O item foi alterado ou removido desde a operação. Nada foi sobrescrito.")
            })?;
        }
        if let Some(entry) = &request.restore {
            self.store.trash.check(entry)?;
        }
        let mut op = match &request.operation {
            Operation::Trash(path) => {
                self.send_to_trash(path)?;
                return Ok(true);
            }
            Operation::Duplicate(path) => Operation::Copy(path.clone(), keep_both(path, path)?),
            op => op.clone(),
        };
        let target = op.target().unwrap().to_owned();
        let creating = matches!(op, Operation::NewFile(_) | Operation::Create(_));
        if !creating && source == target {
            return Err(tr("O item já está nessa pasta.").into());
        }
        let mut replaced = None;
        if exists(&target)? {
            let before = Stamp::read(&target)?;
            let original = if creating {
                None
            } else {
                Some(Stamp::read(source)?)
            };
            // Só substituir um arquivo comum por outro arquivo comum. Links,
            // diretórios, itens iguais e as inversas têm opções não destrutivas.
            let can_replace = request.expected.is_none()
                && original.as_ref().is_some_and(|s| s.id != before.id)
                && source.symlink_metadata().is_ok_and(|m| m.is_file())
                && target.symlink_metadata().is_ok_and(|m| m.is_file());
            match self.control.resolve(&target, can_replace)? {
                Choice::Skip => return Ok(false),
                Choice::KeepBoth => op = retarget(op, keep_both(source, &target)?),
                Choice::Replace => {
                    before.check(&target, false)?;
                    self.send_to_trash(&target)?;
                    replaced = Some(target);
                }
            }
            if let Some(original) = original {
                if let Err(error) = original.check(source, false) {
                    if let Some(previous) = &replaced {
                        self.rollback_replacement(previous);
                    }
                    return Err(error);
                }
            }
        }

        if let Err(error) = self.execute(&op, None, request.restore.as_ref()) {
            if let Some(previous) = replaced {
                // Se a substituição falhar, recuperar o antigo sem sobrescrever
                // uma publicação concorrente. Caso contrário, fica na lixeira.
                self.rollback_replacement(&previous);
            }
            return Err(error);
        }
        Ok(true)
    }

    fn rollback_replacement(&mut self, previous: &Path) {
        let Some(inverse) = self.result.inverse.last() else {
            return;
        };
        let Some(trash) = inverse.restore.as_ref() else {
            return;
        };
        if !matches!(exists(previous), Ok(false)) || self.store.trash.check(trash).is_err() {
            return;
        }
        if inverse.operation.clone().run().is_ok() {
            let _ = self.store.trash.forget(trash);
            self.result
                .relocations
                .push((trash.stored.clone(), previous.to_owned()));
            self.result.inverse.pop();
        }
    }

    fn send_to_trash(&mut self, path: &Path) -> Result<(), String> {
        let entry = self.store.trash.reserve(path)?;
        let op = Operation::Move(path.to_owned(), entry.stored.clone());
        if let Err(error) = self.execute(&op, Some(&entry), None) {
            let _ = self.store.trash.forget(&entry);
            return Err(error);
        }
        Ok(())
    }

    fn execute(
        &mut self,
        op: &Operation,
        trash: Option<&TrashEntry>,
        restoring: Option<&TrashEntry>,
    ) -> Result<(), String> {
        self.control.wait()?;
        let source = op.source();
        let target = op.target().ok_or(tr("Destino inválido."))?;
        // Mover a pasta do diário durante uma operação invalidaria a recuperação.
        if source.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
            let original = source.canonicalize().map_err(|e| e.to_string())?;
            if self
                .store
                .root
                .canonicalize()
                .map_err(|e| e.to_string())?
                .starts_with(&original)
            {
                return Err(tr("A pasta contém o diário ativo do Rustfiles.").into());
            }
        }
        self.journal.before(self.index, op)?;
        let mut published = false;
        let attempt = op.execute(|progress| {
            if progress.stage == Stage::Published {
                published = true;
            }
            self.journal.stage(&progress.stage)?;
            self.control.advance(&progress)
        });
        if let Err(error) = attempt {
            if published {
                self.result
                    .changed_folders
                    .extend(target.parent().map(Path::to_owned));
                self.result.history.details.push(crate::localized!(
                    "Destino publicado · Confira a origem e {}",
                    "Destination published · Check the original and {}",
                    target.display()
                ));
            }
            return Err(error);
        }
        if let Some(entry) = restoring {
            if let Err(error) = self.store.trash.forget(entry) {
                self.result.history.errors.push(crate::localized!(
                    "Restaurado, mas a lixeira não pôde ser atualizada · {error}",
                    "Restored, but could not update trash · {error}"
                ));
            }
        }
        self.result
            .changed_folders
            .extend(target.parent().map(Path::to_owned));
        if matches!(op, Operation::Rename(..) | Operation::Move(..)) {
            self.result
                .changed_folders
                .extend(source.parent().map(Path::to_owned));
            self.result
                .relocations
                .push((source.to_owned(), target.to_owned()));
        }
        let description = if trash.is_some() {
            crate::localized!("Lixeira · {}", "Trash · {}", source.display())
        } else if matches!(op, Operation::Create(_) | Operation::NewFile(_)) || restoring.is_some()
        {
            target.display().to_string()
        } else {
            format!("{} → {}", source.display(), target.display())
        };
        self.result.history.details.push(description);
        let mut inverse = if let Some(entry) = trash {
            Request::restore(entry.clone())
        } else if restoring.is_some() {
            Operation::Trash(target.to_owned()).into()
        } else {
            match op {
                Operation::Move(..) => Operation::Move(target.to_owned(), source.to_owned()),
                Operation::Rename(..) => Operation::Rename(target.to_owned(), source.to_owned()),
                _ => Operation::Trash(target.to_owned()),
            }
            .into()
        };
        match Stamp::read(target) {
            Ok(stamp) => {
                inverse.expected = Some(stamp);
                self.result.inverse.push(inverse);
            }
            Err(error) => self.result.history.errors.push(crate::localized!(
                "Não foi possível registrar Desfazer · {error}",
                "Could not record undo · {error}"
            )),
        }
        Ok(())
    }
}

fn retarget(op: Operation, target: PathBuf) -> Operation {
    match op {
        Operation::NewFile(_) => Operation::NewFile(target),
        Operation::Create(_) => Operation::Create(target),
        Operation::Move(source, _) => Operation::Move(source, target),
        Operation::Rename(source, _) => Operation::Rename(source, target),
        Operation::Copy(source, _) => Operation::Copy(source, target),
        _ => unreachable!("A operação já tem um destino"),
    }
}
