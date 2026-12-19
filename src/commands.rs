use super::*;
use rustfiles::operations::Operation;
use std::path::Component;

fn destination(folder: &std::path::Path, name: &str) -> Result<PathBuf, String> {
    let path = std::path::Path::new(name);
    if !matches!(path.components().next(), Some(Component::Normal(_)))
        || name.contains(['/', '\0', '\n', '\r'])
    {
        return Err("Digite um nome válido, sem barras.".into());
    }
    Ok(folder.join(path))
}

impl Explorer {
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
        let operation = match action {
            Action::Copy | Action::Cut => {
                let path = selected()?;
                let cut = matches!(action, Action::Cut);
                self.message = format!(
                    "{} para {} • Ctrl+V para colar",
                    path.file_name().unwrap().to_string_lossy(),
                    if cut { "mover" } else { "copiar" }
                );
                self.clipboard = Some((path, cut));
                self.editing = None;
                return Ok(());
            }
            Action::Paste => {
                let (source, cut) = self
                    .clipboard
                    .clone()
                    .ok_or("Copie ou recorte um item primeiro.")?;
                let target = folder.join(source.file_name().ok_or("Origem inválida.")?);
                if cut {
                    Operation::Move(source, target)
                } else {
                    Operation::Copy(source, target)
                }
            }
            Action::Create | Action::Rename | Action::Trash => {
                let field = match action {
                    Action::Create => Field::Create,
                    Action::Rename => Field::Rename,
                    _ => Field::Trash,
                };
                self.draft = if field == Field::Create {
                    String::new()
                } else {
                    selected()?
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                };
                self.editing = Some(field);
                return Ok(());
            }
            Action::Confirm => match self.editing {
                Some(Field::Create) => Operation::Create(destination(folder, &self.draft)?),
                Some(Field::Rename) => {
                    Operation::Rename(selected()?, destination(folder, &self.draft)?)
                }
                Some(Field::Trash) => Operation::Trash(selected()?),
                _ => return Ok(()),
            },
            _ => return Ok(()),
        };
        let moving = matches!(operation, Operation::Move(..));
        self.busy = true;
        self.editing = None;
        self.message = "Processando…".into();
        // A cópia pode demorar. A janela continua disponível para navegação.
        let task = cx
            .background_executor()
            .spawn(async move { operation.run() });
        cx.spawn(async move |view, cx| {
            let result = task.await;
            let _ = view.update(cx, |app, cx| {
                app.busy = false;
                if moving && result.is_ok() {
                    app.clipboard = None;
                }
                app.message = match result {
                    Ok(()) => "Operação concluída".into(),
                    Err(error) => error,
                };
                for page in &mut app.pages {
                    page.selected = None;
                    page.reload();
                }
                app.visible.clear();
                app.timing.clear();
                app.watch_loading(cx);
                cx.notify();
            });
        })
        .detach();
        Ok(())
    }
}
