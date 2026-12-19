//! Cada janela tem um trabalho de compactação por vez. Nunca enviar a
//! senha para a linha de comando, histórico, mensagens ou preferências.
use super::*;
use rustfiles::archives;
use std::sync::{
    atomic::{AtomicU8, Ordering},
    Arc,
};

#[derive(Clone, Copy)]
pub enum Command {
    Zip(bool),
    Extract,
    Verify,
    Confirm,
    Cancel,
}

enum Job {
    Zip(Vec<PathBuf>, PathBuf),
    Extract {
        root: PathBuf,
        paths: Vec<PathBuf>,
        dest: PathBuf,
        direct: bool,
    },
    Verify(PathBuf),
}

#[derive(Default)]
pub struct State {
    pub running: Option<(&'static str, u8)>,
    pub pending: Option<Pending>,
}
pub struct Pending {
    job: Job,
    pub password: String,
}

impl Explorer {
    pub fn archive_command(&mut self, command: Command, cx: &mut Context<Self>) {
        use self::Command::*;
        let page = &self.pages[self.active];
        match command {
            Confirm => {
                if self
                    .archive_job
                    .pending
                    .as_ref()
                    .is_some_and(|p| p.password.is_empty())
                {
                    return;
                }
                if let Some(pending) = self.archive_job.pending.take() {
                    self.start_archive(pending.job, pending.password, cx);
                }
            }
            Cancel => {
                self.archive_job.pending = None;
                cx.notify()
            }
            Zip(protected) => {
                let job = Job::Zip(self.selected_paths(), page.tab.path.clone());
                self.request_archive(job, protected, cx)
            }
            Extract | Verify => {
                let Some((root, encrypted)) = page.tab.listing.archive.clone() else {
                    return;
                };
                let job = if matches!(command, Verify) {
                    Job::Verify(root)
                } else {
                    let Some(dir) = root.parent() else { return };
                    Job::Extract {
                        dest: dir.into(),
                        root,
                        paths: self.selected_paths(),
                        direct: false,
                    }
                };
                self.request_archive(job, encrypted, cx)
            }
        }
    }

    pub fn extract_drag(
        &mut self,
        root: PathBuf,
        encrypted: bool,
        paths: Vec<PathBuf>,
        dest: PathBuf,
        cx: &mut Context<Self>,
    ) {
        self.request_archive(
            Job::Extract {
                root,
                paths,
                dest,
                direct: true,
            },
            encrypted,
            cx,
        )
    }

    fn request_archive(&mut self, job: Job, protected: bool, cx: &mut Context<Self>) {
        if self.archive_job.running.is_some() || self.archive_job.pending.is_some() {
            self.message = tr("Aguarde a operação atual.").into();
        } else if protected {
            self.editing = None;
            self.archive_job.pending = Some(Pending {
                job,
                password: String::new(),
            });
        } else {
            self.start_archive(job, String::new(), cx)
        }
        cx.notify();
    }

    pub fn password_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let input = &mut self.archive_job.pending.as_mut().unwrap().password;
        match stroke.key.as_str() {
            "escape" => self.archive_command(Command::Cancel, cx),
            "enter" => self.archive_command(Command::Confirm, cx),
            "backspace" => {
                input.pop();
            }
            "v" if stroke.modifiers.control => {
                if let Some(s) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    input.push_str(&s)
                }
            }
            "space" => input.push(' '),
            _ if !stroke.modifiers.control && !stroke.modifiers.alt => {
                if let Some(s) = &stroke.key_char {
                    input.push_str(s)
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn start_archive(&mut self, job: Job, password: String, cx: &mut Context<Self>) {
        let label = match job {
            Job::Zip(..) => "Compactando ZIP",
            Job::Verify(_) => "Verificando…",
            Job::Extract { .. } => "Extraindo…",
        };
        self.archive_job.running = Some((label, 0));
        self.message.clear();
        let progress = Arc::new(AtomicU8::new(0));
        let value = progress.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = match job {
                Job::Zip(paths, dest) => archives::compress(&paths, &dest, &password, |n| {
                    value.store(n, Ordering::Relaxed)
                })
                .map(Some),
                Job::Verify(root) => archives::verify(&root, &password).map(|_| None),
                Job::Extract {
                    root,
                    paths,
                    dest,
                    direct,
                } => archives::extract(&root, &paths, &dest, direct, &password).map(Some),
            };
            let _ = tx.send(result.map_err(|e| e.to_string()));
        });
        cx.spawn(async move |view, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
            let result = rx.try_recv();
            let waiting = view.update(cx, |app, cx| {
                match result {
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        let next = Some((label, progress.load(Ordering::Relaxed)));
                        if app.archive_job.running != next {
                            app.archive_job.running = next;
                            cx.notify()
                        }
                        return true;
                    }
                    Err(_) => app.message = tr("Leitura interrompida.").into(),
                    Ok(Err(error)) => app.message = error,
                    Ok(Ok(None)) => app.message = tr("Verificação concluída sem erros.").into(),
                    Ok(Ok(Some(path))) => {
                        app.message =
                            rustfiles::localized!("Salvo em {}", "Saved to {}", path.display());
                        if let Some(dir) = path.parent() {
                            app.changed_folders.insert(dir.to_owned());
                        }
                    }
                }
                #[cfg(target_os = "linux")]
                app.notify_desktop(cx);
                app.archive_job.running = None;
                cx.notify();
                false
            });
            if !matches!(waiting, Ok(true)) {
                break;
            }
        })
        .detach();
        cx.notify();
    }
}

#[cfg(all(test, feature = "screenshot"))]
mod tests {
    use super::{archives, preferences, Action, Duration, Explorer, Page};
    use gpui::{point, px, size, Modifiers, MouseButton};
    use std::time::Instant;
    #[gpui::test]
    fn drag_from_zip_to_other_pane(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.txt");
        std::fs::write(&file, "abc").unwrap();
        let archive = archives::compress(&[file], dir.path(), "", |_| {}).unwrap();
        let dest = tempfile::tempdir().unwrap();
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(archive.clone()));
            app.prefs = preferences::Preferences {
                reduce_motion: true,
                ..Default::default()
            };
            app.save = std::sync::mpsc::channel().0;
            app.pages[0].grid = false;
            app.pages.push(Page::new(dest.path().into(), false));
            for page in &mut app.pages {
                let listing = &mut page.tab.listing;
                let deadline = Instant::now() + Duration::from_secs(5);
                while listing.loading {
                    assert!(Instant::now() < deadline);
                    listing.poll();
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
            app.filter_rows();
            app.dispatch(Action::Split, cx);
            app
        });
        cx.simulate_resize(size(px(960.), px(580.)));
        cx.run_until_parked();
        let start = point(px(260.), px(217.));
        let end = point(px(720.), px(150.));
        let keys = Modifiers::default();
        cx.simulate_mouse_down(start, MouseButton::Left, keys);
        cx.simulate_mouse_move(point(px(290.), px(217.)), MouseButton::Left, keys);
        cx.simulate_mouse_move(end, MouseButton::Left, keys);
        cx.simulate_mouse_up(end, MouseButton::Left, keys);
        cx.run_until_parked();
        let deadline = Instant::now() + Duration::from_secs(4);
        while view.read_with(cx, |app, _| app.archive_job.running.is_some()) {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
            cx.executor().advance_clock(Duration::from_millis(60));
            cx.run_until_parked();
        }
        assert_eq!(std::fs::read(dest.path().join("a.txt")).unwrap(), b"abc");
        assert!(archive.exists());
    }
}
