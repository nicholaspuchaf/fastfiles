use super::*;
use rustfiles::locale::tr;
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
        rustfiles::localized!("{count} itens", "{count} items")
    }
}

fn destination(folder: &Path, name: &str) -> Result<PathBuf, String> {
    let path = Path::new(name);
    if !matches!(path.components().next(), Some(Component::Normal(_)))
        || (cfg!(windows) && name.contains(['\\', ':']))
        || name.contains(['/', '\0', '\n', '\r'])
    {
        return Err(tr("Digite um nome válido, sem barras.").into());
    }
    Ok(folder.join(path))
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
        let selected = || page.selected.clone().ok_or(tr("Selecione um item."));
        if self.busy {
            return Err(tr("Aguarde a operação atual.").into());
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
                        self.batch_preview("{nome}-{n:03}{ext}".into(), cx);
                        return Ok(());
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
                        .ok_or(tr("Origem inválida."))?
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
                return Err(tr("Escolha um destino fora da origem.").into());
            }
            let target = folder.join(path.file_name().ok_or(tr("Origem inválida."))?);
            if path == &target {
                return Err(tr("O item já está nessa pasta.").into());
            }
            operations.push(if mode != Transfer::Copy {
                Operation::Move(path.clone(), target)
            } else {
                Operation::Copy(path.clone(), target)
            });
        }
        self.start_batch(operations, mode == Transfer::PasteCut, cx)
    }

    pub(crate) fn start_batch(
        &mut self,
        operations: Vec<Operation>,
        cut: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let title = operations
            .first()
            .ok_or(tr("Selecione um item."))?
            .label()
            .to_string();
        self.enqueue(
            operations.into_iter().map(Into::into).collect(),
            title,
            0,
            cut,
            cx,
        )
    }
}
