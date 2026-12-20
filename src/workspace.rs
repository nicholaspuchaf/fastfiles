// As abas continuam donas do histórico, da seleção e da rolagem. A divisão
// apenas escolhe quais duas abas ficam visíveis e de que lado está o foco.
use super::*;
use rustfiles::locale::tr;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::Path;

pub(crate) struct Workspace {
    pub other: Option<usize>,
    pub active_right: bool,
    pub left_fraction: f32,
    pub other_rows: Vec<usize>,
    pub dragging_divider: bool,
    pub hide_sizes: bool,
    closed: VecDeque<Page>,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            other: None,
            active_right: false,
            left_fraction: 0.5,
            other_rows: Vec::new(),
            dragging_divider: false,
            hide_sizes: false,
            closed: VecDeque::new(),
        }
    }
}

impl Explorer {
    pub(crate) fn refresh_other_pane(&mut self) {
        let Some(index) = self.workspace.other else {
            self.workspace.other_rows.clear();
            return;
        };
        let page = &self.pages[index];
        let listing = &page.tab.listing;
        self.workspace.other_rows = order::visible(
            &listing.entries,
            &page.filter,
            page.hidden,
            page.sort,
            page.reverse,
            listing.loading,
        );
    }

    pub(crate) fn rows_for(&self, index: usize) -> &[usize] {
        if index == self.active {
            &self.visible
        } else {
            &self.workspace.other_rows
        }
    }

    pub(crate) fn move_tab(&mut self, from: usize, to: usize) {
        if from == to || from >= self.pages.len() || to >= self.pages.len() {
            return;
        }
        let page = self.pages.remove(from);
        self.pages.insert(to, page);
        // Os mesmos painéis devem continuar visíveis depois da mudança de ordem.
        let moved = |index| {
            if index == from {
                to
            } else if from < index && index <= to {
                index - 1
            } else if to <= index && index < from {
                index + 1
            } else {
                index
            }
        };
        self.workspace.other = self.workspace.other.map(moved);
        self.active = moved(self.active);
    }

    fn switch_tab(&mut self, index: usize) {
        if self.workspace.other == Some(index) {
            self.workspace.other = Some(self.active);
            self.workspace.active_right = !self.workspace.active_right;
            std::mem::swap(&mut self.visible, &mut self.workspace.other_rows);
        } else if self.active != index {
            self.active = index;
            self.filter_rows();
            return;
        }
        self.active = index;
    }

    fn close_tab(&mut self, index: usize) -> Page {
        let page = self.pages.remove(index);
        if self.workspace.other == Some(index) || self.active == index {
            if self.active == index {
                self.active = self.workspace.other.unwrap_or(index);
            }
            self.workspace.other = None;
            self.workspace.active_right = false;
            self.workspace.other_rows.clear();
        }
        self.workspace.other = self.workspace.other.map(|i| i - usize::from(i > index));
        if self.active > index || self.active == self.pages.len() {
            self.active -= 1;
        }
        self.filter_rows();
        page
    }

    fn toggle_split(&mut self) {
        if self.workspace.other.take().is_some() {
            self.workspace.active_right = false;
        } else {
            if self.pages.len() == 1 {
                let page = &self.pages[0];
                self.pages.push(Page::new(page.tab.path.clone(), page.grid));
            }
            self.workspace.other = Some((self.active + 1) % self.pages.len());
        }
        self.refresh_other_pane();
    }

    fn detach_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        let options = WindowOptions {
            #[cfg(target_os = "linux")]
            app_id: Some("rustfiles".into()),
            #[cfg(target_os = "linux")]
            icon: crate::window_icon(),
            window_background: WindowBackgroundAppearance::Blurred,
            ..Default::default()
        };
        let path = self.pages[index].tab.path.clone();
        // Só transfere a aba depois que a janela do sistema foi criada.
        let source = cx.weak_entity();
        let scroll = self.pages[index].scroll.clone();
        let open = cx.open_window(options, move |window, cx| {
            let detached = source
                .update(cx, |app, cx| {
                    if app.pages.len() < 2 {
                        return None;
                    }
                    let index = app
                        .pages
                        .iter()
                        .position(|page| std::rc::Rc::ptr_eq(&page.scroll.0, &scroll.0))?;
                    let page = app.close_tab(index);
                    app.timing = app.pages[app.active].timing.label();
                    cx.notify();
                    Some(page)
                })
                .ok()
                .flatten();
            cx.new(|cx| {
                let mut app = Explorer::new(window, cx, Some(path));
                if let Some(page) = detached {
                    app.pages[0] = page;
                    app.timing = app.pages[0].timing.label();
                    app.filter_rows();
                }
                app
            })
        });
        cx.spawn(async move |view, cx| {
            if let Err(error) = open.await {
                let _ = view.update(cx, |app, cx| {
                    app.message = rustfiles::localized!(
                        "Falha ao abrir janela: {error}",
                        "Could not open window: {error}"
                    );
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn workspace_action(&mut self, action: &Action, cx: &mut Context<Self>) -> bool {
        match *action {
            Action::Split => self.toggle_split(),
            Action::OtherPane => {
                if let Some(other) = self.workspace.other {
                    self.switch_tab(other);
                }
            }
            Action::New => {
                let page = &self.pages[self.active];
                self.pages.push(Page::new(page.tab.path.clone(), page.grid));
                self.switch_tab(self.pages.len() - 1);
            }
            Action::Switch(index) if index < self.pages.len() => self.switch_tab(index),
            Action::Close(index) if self.pages.len() > 1 && index < self.pages.len() => {
                let mut page = self.close_tab(index);
                // Manter o histórico sem reter listagens enormes de abas fechadas.
                page.tab.listing = Default::default();
                page.clear_selection();
                self.workspace.closed.push_back(page);
                if self.workspace.closed.len() > 20 {
                    self.workspace.closed.pop_front();
                }
            }
            Action::Reopen => {
                if let Some(mut page) = self.workspace.closed.pop_back() {
                    page.reload();
                    self.pages.push(page);
                    self.switch_tab(self.pages.len() - 1);
                } else {
                    self.message = tr("Nenhuma aba fechada").into();
                }
            }
            Action::Detach(index) if self.pages.len() > 1 && index < self.pages.len() => {
                self.detach_tab(index, cx);
            }
            _ => return false,
        }
        self.editing = None;
        self.preview = false;
        self.timing = self.pages[self.active].timing.label();
        self.watch_loading(cx);
        cx.notify();
        true
    }
}

// A sessão guarda caminhos como bytes para preservar nomes não UTF-8 do Linux.
#[derive(Serialize, Deserialize)]
struct SavedPage {
    #[serde(with = "rustfiles::encoded_path")]
    path: PathBuf,
    grid: bool,
    hidden: bool,
}

#[derive(Serialize, Deserialize)]
struct Session {
    pages: Vec<SavedPage>,
    active: usize,
    other: Option<usize>,
    active_right: bool,
    left_fraction: f32,
}

impl Session {
    fn capture(app: &Explorer) -> Self {
        Self {
            pages: app
                .pages
                .iter()
                .map(|page| SavedPage {
                    path: page.tab.path.clone(),
                    grid: page.grid,
                    hidden: page.hidden,
                })
                .collect(),
            active: app.active,
            other: app.workspace.other,
            active_right: app.workspace.active_right,
            left_fraction: app.workspace.left_fraction,
        }
    }

    fn restore(self, app: &mut Explorer) {
        if self.active >= self.pages.len()
            || self.pages.iter().any(|p| {
                !p.path.is_absolute() || p.path.as_os_str().as_encoded_bytes().contains(&0)
            })
        {
            return;
        }
        app.pages = self
            .pages
            .into_iter()
            .map(|saved| {
                let mut page = Page::new(saved.path, saved.grid);
                page.hidden = saved.hidden;
                page
            })
            .collect();
        app.active = self.active;
        app.workspace.other = self
            .other
            .filter(|&i| i < app.pages.len() && i != self.active);
        app.workspace.active_right = self.active_right && app.workspace.other.is_some();
        app.workspace.left_fraction = self.left_fraction.clamp(0.25, 0.75);
        app.filter_rows();
        app.refresh_other_pane();
    }

    fn save(&self, path: &Path) -> std::io::Result<()> {
        let folder = path.parent().expect("session path has a parent");
        std::fs::create_dir_all(folder)?;
        let mut temp = tempfile::NamedTempFile::new_in(folder)?;
        serde_json::to_writer(&mut temp, self)?;
        temp.persist(path)?;
        Ok(())
    }
}

impl Explorer {
    pub(super) fn install_session(&mut self, restore: bool, cx: &mut Context<Self>) {
        let Some(dirs) = directories::BaseDirs::new() else {
            return;
        };
        let path = rustfiles::profile_dir()
            .unwrap_or_else(|| dirs.config_dir().join("rustfiles"))
            .join("session.json");
        if restore {
            if let Some(session) = std::fs::read(&path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Session>(&bytes).ok())
            {
                session.restore(self);
                self.watch_loading(cx);
            }
        }
        // Somente a janela principal grava a sessão, inclusive ao sair com abas destacadas.
        cx.on_release(move |app, _| {
            if let Err(error) = Session::capture(app).save(&path) {
                eprintln!("Não foi possível salvar a sessão: {error}");
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use super::{SavedPage, Session};

    #[test]
    #[cfg(unix)]
    fn session_preserves_paths_and_split() {
        use std::os::unix::ffi::OsStringExt;
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("session.json");
        let session = Session {
            pages: vec![
                SavedPage {
                    path: "/tmp/first".into(),
                    hidden: false,
                    grid: true,
                },
                SavedPage {
                    path: std::ffi::OsString::from_vec(b"/tmp/\xff".to_vec()).into(),
                    hidden: true,
                    grid: false,
                },
            ],
            active: 1,
            other: Some(0),
            active_right: true,
            left_fraction: 0.4,
        };
        session.save(&path).unwrap();
        let loaded: Session = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(loaded.pages[1].path, session.pages[1].path);
        assert!(loaded.pages[0].grid && loaded.pages[1].hidden);
        assert_eq!(loaded.active, 1);
        assert_eq!(loaded.other, Some(0));
        assert!(loaded.active_right);
        assert_eq!(loaded.left_fraction, 0.4);
    }

    #[cfg(feature = "screenshot")]
    #[gpui::test]
    fn tabs_panes_and_file_drag(cx: &mut gpui::TestAppContext) {
        use super::{Explorer, Page};
        use gpui::{point, px, size, Modifiers, MouseButton};
        use std::time::{Duration, Instant};

        let source = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        std::fs::write(source.path().join("arquivo.txt"), b"teste").unwrap();
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(source.path().into()));
            app.prefs = Default::default();
            app.prefs.reduce_motion = true;
            app.save = std::sync::mpsc::channel().0;
            app.pages[0].grid = false;
            app.pages.push(Page::new(target.path().into(), false));
            let deadline = Instant::now() + Duration::from_secs(5);
            for page in &mut app.pages {
                while page.tab.listing.loading {
                    assert!(Instant::now() < deadline);
                    page.tab.listing.poll();
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
            app.filter_rows();
            app
        });
        cx.simulate_resize(size(px(1060.), px(680.)));
        cx.run_until_parked();
        let mouse = MouseButton::Left;
        let keys = Modifiers::default();
        cx.simulate_mouse_down(point(px(90.), px(20.)), mouse, keys);
        cx.simulate_mouse_move(point(px(130.), px(20.)), mouse, keys);
        cx.simulate_mouse_move(point(px(300.), px(20.)), mouse, keys);
        cx.simulate_mouse_up(point(px(300.), px(20.)), mouse, keys);
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |app, _| app.active), 1);
        cx.simulate_keystrokes("f3");
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |app, _| app.workspace.other), Some(0));
        let (left, right) = view.read_with(cx, |app, _| {
            let bounds = |index: usize| app.pages[index].scroll.0.borrow().base_handle.bounds();
            (bounds(1), bounds(0))
        });
        let start = left.origin + point(px(42.), px(14.));
        let dest = right.origin + point(px(42.), px(80.));
        cx.simulate_mouse_down(start, mouse, keys);
        cx.simulate_mouse_move(start + point(px(25.), px(0.)), mouse, keys);
        cx.simulate_mouse_move(dest, mouse, keys);
        cx.simulate_mouse_up(dest, mouse, keys);
        cx.run_until_parked();
        assert_eq!(
            std::fs::read(target.path().join("arquivo.txt")).unwrap(),
            b"teste"
        );
        cx.simulate_click(dest, keys);
        assert_eq!(view.read_with(cx, |app, _| app.active), 0);
        cx.simulate_keystrokes("tab");
        assert_eq!(view.read_with(cx, |app, _| app.active), 1);
        let grip = point(left.right() + px(5.), left.top() + px(32.));
        let moved = grip + point(px(60.), px(0.));
        cx.simulate_mouse_down(grip, mouse, keys);
        cx.simulate_mouse_move(moved, mouse, keys);
        cx.simulate_mouse_up(moved, mouse, keys);
        assert!(view.read_with(cx, |app, _| app.workspace.left_fraction) > 0.55);
        cx.simulate_keystrokes("ctrl-w");
        assert_eq!(view.read_with(cx, |app, _| app.pages.len()), 1);
        cx.simulate_keystrokes("ctrl-shift-t");
        assert_eq!(view.read_with(cx, |app, _| app.pages.len()), 2);
        assert_eq!(
            view.read_with(cx, |app, _| app.pages[app.active].tab.path.clone()),
            source.path()
        );
        cx.simulate_keystrokes("ctrl-shift-w");
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |app, _| app.pages.len()), 1);
    }
}
