use super::*;
use rustfiles::operations::Operation;
use std::path::{Component, Path};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Transfer {
    Copy,
    Move,
    PasteCut,
}

pub(super) fn item_count(count: usize) -> String {
    if count == 1 {
        "1 item".into()
    } else {
        format!("{count} itens")
    }
}

fn destination(folder: &Path, name: &str) -> Result<PathBuf, String> {
    let path = Path::new(name);
    if !matches!(path.components().next(), Some(Component::Normal(_)))
        || name.contains(['/', '\0', '\n', '\r'])
    {
        return Err("Digite um nome válido, sem barras.".into());
    }
    Ok(folder.join(path))
}

struct BatchResult {
    completed: usize,
    changed_folders: HashSet<PathBuf>,
    failures: Vec<(PathBuf, String)>,
}

impl BatchResult {
    fn message(&self) -> String {
        let Some((path, error)) = self.failures.first() else {
            return format!("Concluído · {}", item_count(self.completed));
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        format!(
            "{} concluídos · {} falhas · {name}: {error}",
            self.completed,
            self.failures.len()
        )
    }
}

fn run_batch(operations: Vec<Operation>) -> BatchResult {
    let mut result = BatchResult {
        completed: 0,
        changed_folders: HashSet::new(),
        failures: Vec::new(),
    };
    for operation in operations {
        let path = match &operation {
            Operation::Create(path)
            | Operation::NewFile(path)
            | Operation::Duplicate(path)
            | Operation::Rename(path, _)
            | Operation::Move(path, _)
            | Operation::Copy(path, _)
            | Operation::Trash(path) => path.clone(),
        };
        let target = match &operation {
            Operation::Copy(_, target)
            | Operation::Move(_, target)
            | Operation::Rename(_, target) => target.parent().map(Path::to_owned),
            _ => None,
        };
        let modifies_source = !matches!(operation, Operation::Copy(..));
        match operation.run() {
            Ok(()) => {
                result.completed += 1;
                result.changed_folders.extend(target);
                if modifies_source {
                    result
                        .changed_folders
                        .extend(path.parent().map(Path::to_owned));
                }
            }
            Err(error) => result.failures.push((path, error)),
        }
    }
    result
}

impl Explorer {
    pub(super) fn selected_paths(&self) -> Vec<PathBuf> {
        let page = &self.pages[self.active];
        self.visible
            .iter()
            .map(|&index| &page.tab.listing.entries[index].path)
            .filter(|path| page.selection.contains(*path))
            .cloned()
            .collect()
    }

    pub(super) fn file_action(
        &mut self,
        action: Action,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let page = &self.pages[self.active];
        let folder = &page.tab.path;
        let selected = || page.selected.clone().ok_or("Selecione um item.");
        if self.busy {
            return Err("Aguarde a operação atual.".into());
        }
        self.message.clear();
        let operations = match action {
            Action::Copy | Action::Cut => {
                selected()?;
                self.copy_files(self.selected_paths(), matches!(action, Action::Cut), cx);
                return Ok(());
            }
            Action::Paste => return self.paste_files(folder.clone(), cx),
            Action::Duplicate => self
                .selected_paths()
                .into_iter()
                .map(Operation::Duplicate)
                .collect(),
            Action::Create | Action::NewFile | Action::Rename | Action::Trash => {
                let field = match action {
                    Action::Create => Field::Create,
                    Action::NewFile => Field::NewFile,
                    Action::Rename if page.selection.len() > 1 => {
                        return Err("Selecione apenas um item para renomear.".into());
                    }
                    Action::Rename => Field::Rename,
                    _ => Field::Trash,
                };
                self.draft = if matches!(field, Field::Create | Field::NewFile) {
                    String::new()
                } else if field == Field::Trash && page.selection.len() > 1 {
                    item_count(page.selection.len())
                } else {
                    selected()?
                        .file_name()
                        .ok_or("Origem inválida.")?
                        .to_string_lossy()
                        .into_owned()
                };
                self.editing = Some(field);
                return Ok(());
            }
            Action::Confirm => match self.editing {
                Some(Field::NewFile) => vec![Operation::NewFile(destination(folder, &self.draft)?)],
                Some(Field::Create) => vec![Operation::Create(destination(folder, &self.draft)?)],
                Some(Field::Rename) => vec![Operation::Rename(
                    selected()?,
                    destination(folder, &self.draft)?,
                )],
                Some(Field::Trash) => self
                    .selected_paths()
                    .into_iter()
                    .map(Operation::Trash)
                    .collect(),
                _ => return Ok(()),
            },
            _ => return Ok(()),
        };
        self.start_batch(operations, false, cx)
    }

    pub(super) fn transfer(
        &mut self,
        paths: &[PathBuf],
        folder: &Path,
        mode: Transfer,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let mut operations = Vec::with_capacity(paths.len());
        for path in paths {
            if folder.starts_with(path) {
                return Err("Escolha um destino fora da origem.".into());
            }
            let target = folder.join(path.file_name().ok_or("Origem inválida.")?);
            if path == &target {
                return Err("O item já está nessa pasta.".into());
            }
            operations.push(if mode != Transfer::Copy {
                Operation::Move(path.clone(), target)
            } else {
                Operation::Copy(path.clone(), target)
            });
        }
        self.start_batch(operations, mode == Transfer::PasteCut, cx)
    }

    fn start_batch(
        &mut self,
        operations: Vec<Operation>,
        cut_from_clipboard: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        if self.busy {
            return Err("Aguarde a operação atual.".into());
        }
        if operations.is_empty() {
            return Err("Selecione um item.".into());
        }
        self.busy = true;
        self.editing = None;
        self.message = format!("Processando · {}", item_count(operations.len()));
        let task = cx
            .background_executor()
            .spawn(async move { run_batch(operations) });
        cx.spawn(async move |view, cx| {
            let result = task.await;
            let _ = view.update(cx, |app, cx| {
                app.busy = false;
                app.message = result.message();
                // Repetir Ctrl+V após um recorte parcial só tenta os itens pendentes.
                if cut_from_clipboard {
                    let remaining: Vec<_> =
                        result.failures.into_iter().map(|(path, _)| path).collect();
                    app.local_clipboard = !remaining.is_empty();
                    app.clipboard = (!remaining.is_empty()).then_some((remaining, true));
                }
                // O monitor incorpora estas pastas no próximo ciclo, mesmo sem inotify.
                app.changed_folders.extend(result.changed_folders);
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{run_batch, Operation};

    #[test]
    fn partial_move_reports_only_failed_sources() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let source = root.join("file");
        let missing = root.join("missing");
        let target = root.join("target");
        std::fs::write(&source, b"content").unwrap();
        let result = run_batch(vec![
            Operation::Move(missing.clone(), target.clone()),
            Operation::Move(source, target.clone()),
        ]);
        assert_eq!(result.completed, 1);
        assert_eq!(result.failures.len(), 1);
        assert_eq!(result.failures[0].0, missing);
        assert_eq!(std::fs::read(target).unwrap(), b"content");
    }
}
