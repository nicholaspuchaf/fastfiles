mod commands;
mod selection;
mod drag;
use std::collections::HashSet;
mod performance;
mod preferences;
#[cfg(feature = "screenshot")]
mod screenshot;
mod ui;
use performance::Timing;

use gpui::{prelude::*, *};
use rustfiles::navigation::Tab;
use std::{path::PathBuf, process::Command, time::Duration};

struct Page {
    grid: bool,
    reverse: bool,
    timing: Timing,
    tab: Tab,
    scroll: UniformListScrollHandle,
    selected: Option<PathBuf>,
    selection: HashSet<PathBuf>,
    anchor: Option<PathBuf>,
}

impl Page {
    fn reload(&mut self) {
        self.timing = Timing::default();
        self.clear_selection();
        self.tab.refresh();
    }

    fn new(path: PathBuf, grid: bool) -> Self {
        Self {
            grid,
            reverse: false,
            timing: Timing::default(),
            tab: Tab::new(path),
            scroll: UniformListScrollHandle::new(),
            selected: None,
            selection: HashSet::new(),
            anchor: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Field {
    Address,
    Filter,
    Create,
    Rename,
    Trash,
}

#[derive(Clone)]
enum Action {
    Activate(PathBuf),
    CopyPath,
    Details,
    Properties,
    ToggleSidebar,
    Settings,
    Theme(ui::design::Theme),
    Density,
    Grid(bool),
    Glass,
    Motion,
    Preview,
    Reverse,
    ClearFilter,
    Create,
    Rename,
    Copy,
    Cut,
    Paste,
    Trash,
    Confirm,
    Cancel,
    Back,
    Forward,
    Up,
    Refresh,
    Open(PathBuf),
    New,
    Switch(usize),
    Close(usize),
    Edit(Field),
}

struct Explorer {
    media: ui::media::Media,
    preview: bool,
    style: ui::design::Palette,
    layout: ui::design::Layout,
    prefs: preferences::Preferences,
    save: std::sync::mpsc::Sender<preferences::Preferences>,
    theme_override: Option<ui::design::Theme>,
    menu: Option<ui::panels::Menu>,
    settings: bool,

    polling: bool,
    clipboard: Option<(Vec<PathBuf>, bool)>,
    busy: bool,
    draft: String,
    message: String,
    timing: String,
    pages: Vec<Page>,
    active: usize,
    focus: FocusHandle,
    editing: Option<Field>,
    address: String,
    filter: String,
    visible: Vec<usize>,
    places: Vec<(String, PathBuf)>,
}

impl Explorer {
    fn new(window: &mut Window, cx: &mut Context<Self>, start: Option<PathBuf>) -> Self {
        let home = std::env::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let start = start.unwrap_or(home.clone());
        let mut places = vec![("Início".into(), home)];
        if let Some(dirs) = directories::UserDirs::new() {
            for (name, path) in [
                ("Downloads", dirs.download_dir()),
                ("Documentos", dirs.document_dir()),
                ("Imagens", dirs.picture_dir()),
                ("Música", dirs.audio_dir()),
                ("Vídeos", dirs.video_dir()),
                ("Área de trabalho", dirs.desktop_dir()),
            ] {
                if let Some(path) = path {
                    places.push((name.into(), path.to_owned()));
                }
            }
        }
        places.push(("Sistema".into(), "/".into()));
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let prefs = preferences::Preferences::load();
        let mut app = Self {
            media: Default::default(),
            preview: false,
            style: ui::design::DARK,
            layout: Default::default(),
            prefs,
            save: preferences::writer(),
            menu: None,
            theme_override: match std::env::var("RUSTFILES_THEME").as_deref() {
                Ok("dark") => Some(ui::design::Theme::Dark),
                Ok("light") => Some(ui::design::Theme::Light),
                _ => Default::default(),
            },

            settings: false,

            polling: false,
            clipboard: None,
            busy: false,
            draft: String::new(),
            message: String::new(),
            timing: String::new(),
            pages: vec![Page::new(start, prefs.grid)],
            active: 0,
            focus,
            editing: None,
            address: String::new(),
            filter: String::new(),
            visible: vec![],
            places,
        };
        app.watch_loading(cx);
        app
    }

    fn watch_loading(&mut self, cx: &mut Context<Self>) {
        if self.polling || !self.pages.iter().any(|page| page.tab.listing.loading) {
            return;
        }
        self.polling = true;
        // Só redesenha quando a leitura em segundo plano entrega novos dados.
        cx.spawn(async move |view, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(10))
                .await;
            let pending = view.update(cx, |app, cx| {
                for (index, other) in app.pages.iter_mut().enumerate() {
                    if index != app.active && other.tab.listing.poll() {
                        other.timing.record(&other.tab.listing);
                    }
                }
                let page = &mut app.pages[app.active];
                if page.tab.listing.poll() {
                    app.timing = page.timing.record(&page.tab.listing);
                    app.filter_rows();
                    cx.notify();
                }
                app.polling = app.pages.iter().any(|page| page.tab.listing.loading);
                app.polling
            });
            if !matches!(pending, Ok(true)) {
                break;
            }
        })
        .detach();
    }

    fn filter_rows(&mut self) {
        let query = self.filter.to_lowercase();
        let entries = &self.pages[self.active].tab.listing.entries;
        self.visible = (0..entries.len())
            .filter(|&i| query.is_empty() || entries[i].name.to_lowercase().contains(&query))
            .collect();
        if self.pages[self.active].reverse && !self.pages[self.active].tab.listing.loading {
            let split = self.visible.partition_point(|&index| entries[index].is_dir);
            self.visible[..split].reverse();
            self.visible[split..].reverse();
        }
    }

    fn dispatch(&mut self, action: Action, cx: &mut Context<Self>) {
        self.menu = None;
        if matches!(
            action,
            Action::Details
                | Action::Properties
                | Action::ToggleSidebar
                | Action::Theme(_)
                | Action::Grid(_)
                | Action::Glass
                | Action::Motion
                | Action::Density
                | Action::Settings
        ) {
            match action {
                Action::Details => self.prefs.details = !self.prefs.details,
                Action::Properties => self.prefs.details = true,
                Action::ToggleSidebar => self.prefs.collapsed = !self.prefs.collapsed,
                Action::Theme(theme) => {
                    self.prefs.theme = theme;
                    self.theme_override = None;
                }
                Action::Grid(grid) => {
                    let page = &mut self.pages[self.active];
                    page.grid = grid;
                    self.prefs.grid = grid;
                    page.scroll = UniformListScrollHandle::new();
                    self.scroll_to_selection();
                }
                Action::Glass => self.prefs.opaque = !self.prefs.opaque,
                Action::Motion => self.prefs.reduce_motion = !self.prefs.reduce_motion,
                Action::Density => {
                    self.prefs.density = (self.prefs.density + 1) % ui::design::ROW_HEIGHTS.len()
                }
                Action::Settings => self.settings = !self.settings,
                _ => unreachable!(),
            }
            if !matches!(action, Action::Settings) {
                let _ = self.save.send(self.prefs);
            }
            cx.notify();
            return;
        }
        if matches!(
            action,
            Action::Create
                | Action::Rename
                | Action::Copy
                | Action::Cut
                | Action::Paste
                | Action::Trash
                | Action::Confirm
        ) {
            if let Err(error) = self.file_action(action, cx) {
                self.message = error;
            }
            cx.notify();
            return;
        }
        if !self.busy {
            self.message.clear();
        }
        self.editing = None;
        let navigating = matches!(
            action,
            Action::Back | Action::Forward | Action::Up | Action::Open(_)
        );
        let page = &mut self.pages[self.active];
        let previous = page.tab.path.clone();
        match action {
            Action::Preview => self.preview = !self.preview && page.selected.is_some(),
            Action::Activate(path) => {
                self.activate(path, cx);
                cx.notify();
                return;
            }
            Action::CopyPath => {
                let path = page.selected.as_ref().unwrap_or(&page.tab.path);
                cx.write_to_clipboard(ClipboardItem::new_string(
                    path.to_string_lossy().into_owned(),
                ));
                self.message = "Caminho copiado".into();
            }
            Action::Reverse => page.reverse = !page.reverse,
            Action::ClearFilter => self.filter.clear(),
            Action::Back => page.tab.back(),
            Action::Forward => page.tab.forward(),
            Action::Up => page.tab.up(),
            Action::Refresh => page.reload(),
            Action::Open(path) if path == previous => page.reload(),
            Action::Open(path) => page.tab.navigate(path),
            Action::New => {
                let grid = page.grid;
                self.pages.push(Page::new(previous.clone(), grid));
                self.active = self.pages.len() - 1;
            }
            Action::Switch(index) => self.active = index,
            Action::Close(index) => {
                if self.pages.len() > 1 {
                    self.pages.remove(index);
                    if index < self.active || self.active == self.pages.len() {
                        self.active -= 1;
                    }
                }
            }
            Action::Edit(field) => {
                self.editing = Some(field);
                self.address = previous.display().to_string();
            }
            _ => {}
        }
        let page = &mut self.pages[self.active];
        if navigating && page.tab.path != previous {
            self.filter.clear();
            page.timing = Timing::default();
        }
        self.timing = page.timing.label();
        if navigating
            && page.tab.path != previous
            && page.tab.listing.loading
            && page.tab.listing.entries.is_empty()
        {
            page.scroll = UniformListScrollHandle::new();
            page.clear_selection();
        }
        self.watch_loading(cx);
        self.filter_rows();
        cx.notify();
    }

    fn activate(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let entries = &self.pages[self.active].tab.listing.entries;
        if let Some(entry) = entries.iter().find(|item| item.path == path) {
            if entry.is_dir {
                self.dispatch(Action::Open(path), cx);
            } else {
                std::thread::spawn(move || {
                    if let Err(error) = Command::new("xdg-open").arg(path).status() {
                        eprintln!("{error}");
                    }
                });
            }
        }
    }

    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let key = stroke.key.as_str();
        let modifiers = stroke.modifiers;
        if self.preview {
            if matches!(key, "space" | "escape") {
                self.dispatch(Action::Preview, cx);
            }
            return;
        }
        if self.menu.is_some() {
            return self.menu_key(key, cx);
        }
        if self.editing.is_none() {
            if key == "space" && !modifiers.control && !modifiers.alt {
                return self.dispatch(Action::Preview, cx);
            }
            if modifiers.control && matches!(key, "1" | "2") {
                return self.dispatch(Action::Grid(key == "2"), cx);
            }
            if modifiers.alt && key == "enter" {
                return self.dispatch(Action::Properties, cx);
            }
            if modifiers.control && modifiers.shift && key == "c" {
                return self.dispatch(Action::CopyPath, cx);
            }
            if !modifiers.alt && modifiers.control && key == "a" {
                self.select_all();
                cx.notify();
                return;
            }
            if !modifiers.alt && self.move_cursor(key, modifiers.shift) {
                cx.notify();
                return;
            }
            let command = match (modifiers.control, key) {
                (true, "n") if modifiers.shift => Some(Action::Create),
                (true, "c") => Some(Action::Copy),
                (true, "x") => Some(Action::Cut),
                (true, "v") => Some(Action::Paste),
                (false, "delete") => Some(Action::Trash),
                (false, "f2") => Some(Action::Rename),
                _ => None,
            };
            if let Some(action) = command {
                return self.dispatch(action, cx);
            }
        }
        let shortcut = match (modifiers.control, modifiers.alt, key) {
            (true, false, "t") => Some(Action::New),
            (true, false, "w") => Some(Action::Close(self.active)),
            (false, true, "d") | (true, false, "l") => Some(Action::Edit(Field::Address)),
            (true, false, "f") => Some(Action::Edit(Field::Filter)),
            (false, true, "left") => Some(Action::Back),
            (false, true, "right") => Some(Action::Forward),
            (false, true, "up") => Some(Action::Up),
            (_, _, "f5") => Some(Action::Refresh),
            _ => None,
        };
        if let Some(action) = shortcut {
            return self.dispatch(action, cx);
        }
        if key == "escape" {
            if !self.settings && self.editing.is_none() {
                self.pages[self.active].clear_selection();
            }
            self.settings = false;
            self.editing = None;
            cx.notify();
            return;
        }
        if key == "enter" {
            if matches!(
                self.editing,
                Some(Field::Create | Field::Rename | Field::Trash)
            ) {
                return self.dispatch(Action::Confirm, cx);
            }
            match self.editing.take() {
                Some(Field::Create | Field::Rename | Field::Trash) => unreachable!(),
                Some(Field::Address) => {
                    let path = self.pages[self.active].tab.path.join(&self.address);
                    self.dispatch(Action::Open(path), cx);
                }
                Some(Field::Filter) => cx.notify(),
                None => {
                    if let Some(path) = self.pages[self.active].selected.clone() {
                        self.activate(path, cx)
                    }
                }
            }
            return;
        }
        let Some(field) = self.editing else { return };
        if field == Field::Trash {
            return;
        }
        let input = if matches!(field, Field::Create | Field::Rename) {
            &mut self.draft
        } else if field == Field::Filter {
            &mut self.filter
        } else {
            &mut self.address
        };
        match key {
            "u" if modifiers.control => input.clear(),
            "backspace" => {
                input.pop();
            }
            "v" if modifiers.control => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    input.push_str(text.trim_end());
                }
            }
            "space" => input.push(' '),
            _ if !modifiers.control && !modifiers.alt => {
                if let Some(text) = &stroke.key_char {
                    input.push_str(text);
                }
            }
            _ => return,
        }
        if field == Field::Filter {
            for page in &mut self.pages {
                page.clear_selection();
            }
            self.filter_rows();
        }
        cx.notify();
    }
}

fn main() {
    let argument = std::env::args_os().nth(1);
    if argument.as_deref() == Some(std::ffi::OsStr::new("--screenshot")) {
        #[cfg(feature = "screenshot")]
        {
            if let Err(error) = screenshot::capture() {
                eprintln!("Falha na captura: {error}");
                std::process::exit(1);
            }
            return;
        }
        #[cfg(not(feature = "screenshot"))]
        {
            eprintln!("Use cargo run --release --features screenshot -- --screenshot");
            std::process::exit(2);
        }
    }
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--bench")) {
        if let Err(error) = performance::benchmark() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }
    let start = argument.and_then(|path| std::path::absolute(path).ok());
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1060.), px(680.)), cx);
            cx.open_window(
                WindowOptions {
                    window_background: WindowBackgroundAppearance::Blurred,
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |window, cx| cx.new(|cx| Explorer::new(window, cx, start)),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
