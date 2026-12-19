use super::Explorer;
use gpui::Context;
use rustfiles::locale::tr;
use rustfiles::transfer::{Choice, Control, History, Recovery, Request, Store, TrashEntry};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::Duration,
};

fn relocate<T>(values: &mut HashMap<PathBuf, T>, from: &Path, to: &Path) {
    if to.to_str().is_none() {
        return;
    }
    let changes: Vec<_> = values
        .keys()
        .filter_map(|path| {
            let suffix = path.strip_prefix(from).ok()?;
            let dest = if suffix.as_os_str().is_empty() {
                to.to_owned()
            } else {
                to.join(suffix)
            };
            Some((path.clone(), dest))
        })
        .collect();
    for (source, dest) in changes {
        if let Some(value) = values.remove(&source) {
            values.insert(dest, value);
        }
    }
}

#[derive(Clone)]
pub enum Command {
    History,
    Trash,
    Close,
    Toggle,
    Pause(usize),
    Cancel(usize),
    Answer(usize, Choice),
    All(usize),
    Restore(usize),
    Undo,
    Redo,
    Retry(usize),
    Dismiss(usize),
    Recover(usize),
}
pub struct Job {
    pub id: usize,
    pub control: Control,
    pub all: bool,
}
#[derive(Default)]
pub enum Panel {
    #[default]
    Closed,
    History(Vec<History>),
    Trash(Vec<TrashEntry>),
    Recovery(Vec<Recovery>),
}
#[derive(Default)]
pub struct Manager {
    pub jobs: Vec<Job>,
    pub collapsed: bool,
    pub panel: Panel,
    pub notice: String,
    serial: usize,
    undo: Vec<Vec<Request>>,
    redo: Vec<Vec<Request>>,
    pub store: Option<Store>,
    #[cfg(test)]
    temp: Option<tempfile::TempDir>,
}
impl Manager {
    fn storage(&mut self) -> Result<Store, String> {
        if self.store.is_none() {
            #[cfg(test)]
            {
                let temp = tempfile::tempdir().unwrap();
                self.store = Some(Store::new(
                    temp.path().join("state"),
                    temp.path().join("Trash"),
                ));
                self.temp = Some(temp);
            }
            #[cfg(not(test))]
            {
                self.store = Store::system();
            }
        }
        self.store
            .clone()
            .ok_or(tr("Diretório de dados indisponível.").into())
    }
}
impl Drop for Manager {
    fn drop(&mut self) {
        for j in &self.jobs {
            j.control.cancel();
        }
    }
}
impl Explorer {
    pub fn check_recovery(&mut self, cx: &mut Context<Self>) {
        let Ok(store) = self.jobs.storage() else {
            return;
        };
        let task = cx
            .background_executor()
            .spawn(async move { store.interrupted() });
        cx.spawn(async move |view, cx| {
            let result = task.await;
            let _ = view.update(cx, |app, cx| {
                match result {
                    Ok(items) if !items.is_empty() => app.jobs.panel = Panel::Recovery(items),
                    Err(e) => app.message = e,
                    _ => return,
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub fn job_command(&mut self, cmd: Command, cx: &mut Context<Self>) {
        self.editing = None;
        if let Err(e) = self.do_job_command(cmd, cx) {
            self.message = e;
        }
        cx.notify();
    }
    fn do_job_command(&mut self, cmd: Command, cx: &mut Context<Self>) -> Result<(), String> {
        use Command::*;
        let store = self.jobs.storage()?;
        match cmd {
            Close => self.jobs.panel = Panel::Closed,
            Toggle => self.jobs.collapsed = !self.jobs.collapsed,
            Pause(id) | Cancel(id) | All(id) | Answer(id, _) => {
                if let Some(job) = self.jobs.jobs.iter_mut().find(|j| j.id == id) {
                    match cmd {
                        Pause(_) => job.control.pause_or_resume(),
                        Cancel(_) => job.control.cancel(),
                        All(_) => job.all = !job.all,
                        Answer(_, c) => job.control.answer(c, job.all),
                        _ => {}
                    }
                }
            }
            History | Trash => {
                let task = cx.background_executor().spawn(async move {
                    if matches!(cmd, Trash) {
                        store.trash.list().map(Panel::Trash)
                    } else {
                        store.history().map(Panel::History)
                    }
                });
                cx.spawn(async move |view, cx| {
                    let result = task.await;
                    let _ = view.update(cx, |app, cx| {
                        match result {
                            Ok(panel) => app.jobs.panel = panel,
                            Err(e) => app.message = e,
                        }
                        cx.notify()
                    });
                })
                .detach();
            }
            Restore(i) => {
                if let Panel::Trash(items) = &self.jobs.panel {
                    let req = Request::restore(items[i].clone());
                    self.jobs.panel = Panel::Closed;
                    self.enqueue(vec![req], tr("Restaurar").into(), 0, false, cx)?;
                }
            }
            Retry(i) | Dismiss(i) | Recover(i) => {
                if let Panel::Recovery(items) = &self.jobs.panel {
                    let item = items[i].clone();
                    if matches!(cmd, Dismiss(_)) {
                        store.dismiss(&item)?;
                        self.jobs.panel = Panel::Closed;
                        self.check_recovery(cx);
                    } else {
                        let req = if matches!(cmd, Retry(_)) {
                            item.retry.ok_or(tr("Cópia indisponível"))?
                        } else {
                            rustfiles::operations::Operation::Move(
                                item.original.ok_or(tr("Origem ausente"))?,
                                item.operation.source().into(),
                            )
                            .into()
                        };
                        self.jobs.panel = Panel::Closed;
                        self.enqueue(vec![req], tr("Recuperar").into(), 0, false, cx)?;
                    }
                }
            }
            Undo | Redo => {
                if !self.jobs.jobs.is_empty() {
                    return Err(tr("Aguarde as transferências.").into());
                }
                let undo = matches!(cmd, Undo);
                let stack = if undo {
                    &mut self.jobs.undo
                } else {
                    &mut self.jobs.redo
                };
                let batch = stack.pop().ok_or(tr("Nenhuma operação disponível."))?;
                self.enqueue(
                    batch,
                    if undo { tr("Desfazer") } else { tr("Refazer") }.into(),
                    if undo { 1 } else { 2 },
                    false,
                    cx,
                )?;
            }
        }
        Ok(())
    }
    pub fn enqueue(
        &mut self,
        batch: Vec<Request>,
        title: String,
        direction: u8,
        cut: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let store = self.jobs.storage()?;
        if self.jobs.jobs.len() >= 4 {
            return Err(tr("Quatro operações ativas. Aguarde uma concluir.").into());
        }
        if batch.is_empty() {
            return Err(tr("Selecione um item.").into());
        }
        self.editing = None;
        let original = cut.then(|| self.clipboard.clone());
        self.jobs.serial += 1;
        let id = self.jobs.serial;
        let control = Control::default();
        self.jobs.jobs.push(Job {
            id,
            control: control.clone(),
            all: false,
        });
        self.jobs.panel = Panel::Closed;
        self.jobs.collapsed = false;
        self.jobs.notice.clear();
        let worker = cx
            .background_executor()
            .spawn(async move { store.run(batch, &control, title) });
        cx.spawn(async move |view, cx| {
            let result = worker.await;
            let _ = view.update(cx, |app, cx| {
                app.jobs.jobs.retain(|j| j.id != id);
                app.message = result.history.summary();
                #[cfg(target_os = "linux")]
                app.notify_desktop(cx);
                app.jobs.notice = app.message.clone();
                let notice = app.jobs.notice.clone();
                cx.spawn(async move |view, cx| {
                    cx.background_executor().timer(Duration::from_secs(4)).await;
                    let _ = view.update(cx, |app, cx| {
                        if app.jobs.notice == notice {
                            app.jobs.notice.clear();
                            cx.notify();
                        }
                    });
                })
                .detach();
                app.changed_folders.extend(result.changed_folders);
                if !result.relocations.is_empty()
                    && (!app.prefs.tags.is_empty() || !app.prefs.folder_icons.is_empty())
                {
                    for (from, to) in result.relocations {
                        relocate(&mut app.prefs.tags, &from, &to);
                        relocate(&mut app.prefs.folder_icons, &from, &to);
                    }
                    let _ = app.save.send(app.prefs.clone());
                }
                for page in &app.pages {
                    if page.recursive
                        && app
                            .changed_folders
                            .iter()
                            .any(|p| p.starts_with(&page.tab.path))
                    {
                        app.changed_folders.insert(page.tab.path.clone());
                    }
                }
                if original.as_ref() == Some(&app.clipboard) {
                    let paths: Vec<_> = result
                        .remaining
                        .iter()
                        .map(|r| r.operation.source().to_owned())
                        .collect();
                    app.local_clipboard = !paths.is_empty();
                    app.clipboard = (!paths.is_empty()).then_some((paths, true));
                }
                if direction != 0 && !result.remaining.is_empty() {
                    if direction == 1 {
                        &mut app.jobs.undo
                    } else {
                        &mut app.jobs.redo
                    }
                    .push(result.remaining);
                }
                if !result.inverse.is_empty() {
                    if direction == 0 {
                        app.jobs.redo.clear();
                    }
                    let stack = if direction == 1 {
                        &mut app.jobs.redo
                    } else {
                        &mut app.jobs.undo
                    };
                    stack.push(result.inverse);
                    if stack.len() > 50 {
                        stack.remove(0);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.spawn(async move |view, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            if !matches!(
                view.update(cx, |app, cx| {
                    if app.jobs.jobs.iter().any(|j| j.id == id) {
                        cx.notify();
                        true
                    } else {
                        false
                    }
                }),
                Ok(true)
            ) {
                break;
            }
        })
        .detach();
        cx.notify();
        Ok(())
    }
}
