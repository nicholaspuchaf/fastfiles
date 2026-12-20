#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
mod archive_jobs;
mod clipboard;
mod commands;
mod desktop;
mod folder_size;
#[cfg(target_os = "linux")]
mod linux;
mod productivity;
mod transfers;
mod volumes;
mod watch;
mod workspace;
use rustfiles::locale::tr;
use rustfiles::order::{self, SortKey};
mod drag;
mod selection;
use std::collections::HashSet;
mod performance;
mod preferences;
mod profile;
#[cfg(feature = "screenshot")]
mod screenshot;
mod ui;
use performance::Timing;

use gpui::{prelude::*, *};
use rustfiles::navigation::Tab;
use std::{path::PathBuf, process::Command, time::Duration};

struct Page {
    filter: String,
    recursive: bool,
    sort: SortKey,
    hidden: bool,
    grid: bool,
    reverse: bool,
    timing: Timing,
    tab: Tab,
    scroll: UniformListScrollHandle,
    selected: Option<PathBuf>,
    selection: HashSet<PathBuf>,
    selection_bytes: u64,
    anchor: Option<PathBuf>,
}

impl Page {
    fn load_view(&mut self) {
        if self.recursive {
            self.tab.listing.search(self.tab.path.clone(), self.hidden);
        } else {
            self.tab.refresh();
        }
    }

    fn reload(&mut self) {
        self.timing = Timing::default();
        self.clear_selection();
        self.load_view();
    }

    fn new(path: PathBuf, grid: bool) -> Self {
        Self {
            grid,
            filter: String::new(),
            recursive: false,
            sort: SortKey::Name,
            hidden: false,
            reverse: false,
            timing: Timing::default(),
            tab: Tab::new(path),
            scroll: UniformListScrollHandle::new(),
            selected: None,
            selection: HashSet::new(),
            selection_bytes: 0,
            anchor: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Field {
    Address,
    Filter,
    Create,
    NewFile,
    Rename,
    Trash,
}

#[derive(Clone)]
enum Action {
    #[cfg(target_os = "linux")]
    Linux(linux::Cmd),
    Archive(archive_jobs::Command),
    Direct(ui::media::Control),
    Language(rustfiles::locale::Language),
    Jobs(transfers::Command),
    Product(productivity::Command),
    Split,
    OtherPane,
    Reopen,
    Detach(usize),
    Activate(PathBuf),
    CopyPath,
    Details,
    Properties,
    ToggleSidebar,
    Settings,
    Theme(ui::design::Theme),
    Density,
    Grid(bool),
    Submenu(ui::panels::Submenu),
    FolderIcon(PathBuf, usize),
    Accent(Option<u32>),
    Quality(ui::design::Quality),
    Glass,
    Motion,
    Preview,
    Reverse,
    Sort(SortKey),
    Favorite(PathBuf),
    Hidden,
    Terminal,
    Duplicate,
    ClearFilter,
    Create,
    NewFile,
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

struct InterfaceLanguage(rustfiles::locale::Language);
impl Global for InterfaceLanguage {}

struct Explorer {
    #[cfg(target_os = "linux")]
    linux: linux::State,
    archive_job: archive_jobs::State,
    jobs: transfers::Manager,
    product: productivity::State,
    workspace: workspace::Workspace,
    gestures: ui::gestures::Gestures,
    volumes: Vec<volumes::Volume>,
    folder_size: Option<folder_size::FolderSize>,
    media: ui::media::Media,
    preview: bool,
    effects: ui::effects::Effects,
    applied_opaque: bool,
    custom_theme: Option<ui::design::Palette>,
    style: ui::design::Palette,
    layout: ui::design::Layout,
    prefs: preferences::Preferences,
    save: std::sync::mpsc::Sender<preferences::Preferences>,
    theme_override: Option<ui::design::Theme>,
    menu: Option<ui::panels::Menu>,
    settings: bool,

    polling: bool,
    changed_folders: HashSet<PathBuf>,
    local_clipboard: bool,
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
        #[cfg(unix)]
        places.push(("Sistema".into(), "/".into()));
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        cx.observe_window_activation(window, |_, _, cx| cx.notify())
            .detach();
        let mut prefs = preferences::Preferences::load();
        if let Some(current) = cx.try_global::<InterfaceLanguage>() {
            prefs.language = current.0;
        } else {
            prefs.language.apply();
            cx.set_global(InterfaceLanguage(prefs.language));
        }
        // Detached windows share the same preference. A later save from a
        // different window must not overwrite the selected language.
        cx.observe_global::<InterfaceLanguage>(|app, cx| {
            app.prefs.language = cx.global::<InterfaceLanguage>().0;
            app.menu = None;
            app.message.clear();
            app.jobs.notice.clear();
            app.timing = app.pages[app.active].timing.label();
            cx.notify();
        })
        .detach();
        let mut app = Self {
            #[cfg(target_os = "linux")]
            linux: Default::default(),
            archive_job: Default::default(),
            jobs: Default::default(),
            product: Default::default(),
            workspace: Default::default(),
            gestures: Default::default(),
            volumes: Default::default(),
            folder_size: None,
            media: Default::default(),
            preview: false,
            effects: Default::default(),
            applied_opaque: false,
            custom_theme: preferences::Preferences::custom_theme(),
            style: ui::design::DARK,
            layout: Default::default(),
            prefs: prefs.clone(),
            save: preferences::writer(),
            menu: None,
            theme_override: match std::env::var("RUSTFILES_THEME").as_deref() {
                Ok("dark") => Some(ui::design::Theme::Dark),
                Ok("light") => Some(ui::design::Theme::Light),
                _ => Default::default(),
            },

            settings: false,

            polling: false,
            changed_folders: HashSet::new(),
            local_clipboard: false,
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
            visible: vec![],
            places,
        };
        app.watch_loading(cx);
        if !cfg!(test)
            && std::env::args_os().nth(1).as_deref() != Some(std::ffi::OsStr::new("--screenshot"))
        {
            app.start_monitor(cx);
            let owner = cx.weak_entity();
            window.on_window_should_close(cx, move |_, cx| {
                owner
                    .update(cx, |app, cx| {
                        if app.jobs.jobs.is_empty() && app.archive_job.running.is_none() {
                            return true;
                        }
                        app.jobs.panel = transfers::Panel::Closed;
                        app.jobs.collapsed = false;
                        app.message =
                            tr("Aguarde a conclusão ou cancele as transferências antes de fechar.")
                                .into();
                        cx.notify();
                        false
                    })
                    .unwrap_or(true)
            });
            if !std::env::args_os()
                .nth(1)
                .is_some_and(|s| s == "--bench-ui" || s.as_encoded_bytes().starts_with(b"--pick-"))
            {
                app.check_recovery(cx);
            }
        }
        app
    }

    fn picking(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            self.linux.picker.is_some()
        }
        #[cfg(not(target_os = "linux"))]
        {
            false
        }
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
                let mut refresh_other = false;
                for (index, other) in app.pages.iter_mut().enumerate() {
                    if index != app.active && other.tab.listing.poll() {
                        other.timing.record(&other.tab.listing);
                        refresh_other |= app.workspace.other == Some(index);
                    }
                }
                if refresh_other {
                    app.refresh_other_pane();
                    cx.notify();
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
        let page = &self.pages[self.active];
        let listing = &page.tab.listing;
        self.visible = order::visible(
            &listing.entries,
            &page.filter,
            page.hidden,
            page.sort,
            page.reverse,
            listing.loading,
        );
    }

    fn dispatch(&mut self, action: Action, cx: &mut Context<Self>) {
        if let Action::Submenu(submenu) = action {
            return self.submenu(submenu, cx);
        }
        self.menu = None;
        #[cfg(target_os = "linux")]
        {
            if self.linux.picker.is_some()
                && !matches!(
                    action,
                    Action::Open(_)
                        | Action::Activate(_)
                        | Action::Back
                        | Action::Forward
                        | Action::Up
                        | Action::Refresh
                        | Action::Hidden
                        | Action::Sort(_)
                        | Action::Reverse
                        | Action::Edit(Field::Address | Field::Filter)
                        | Action::ClearFilter
                        | Action::Linux(linux::Cmd::Accept | linux::Cmd::Cancel | linux::Cmd::Name)
                )
            {
                return;
            }
            if let Action::Linux(command) = action {
                return self.linux_command(command, cx);
            }
            if matches!(action, Action::Open(_)) {
                self.linux.panel = false;
            }
        }
        if let Action::Archive(command) = action {
            return self.archive_command(command, cx);
        }
        if self.archive_job.pending.is_some() {
            return;
        }
        if self.pages[self.active].tab.listing.archive.is_some()
            && matches!(
                action,
                Action::Create
                    | Action::NewFile
                    | Action::Rename
                    | Action::Trash
                    | Action::Paste
                    | Action::Cut
                    | Action::Copy
                    | Action::Duplicate
                    | Action::Terminal
                    | Action::Preview
                    | Action::Product(
                        productivity::Command::Batch | productivity::Command::Editor(_)
                    )
            )
        {
            self.message = tr("Somente leitura. Extraia os itens primeiro.").into();
            cx.notify();
            return;
        }
        match action {
            Action::Direct(cmd) => return self.direct(cmd, cx),
            Action::Jobs(cmd) => return self.job_command(cmd, cx),
            Action::Product(cmd) => return self.product_command(cmd, cx),
            _ => {}
        }
        if self.workspace_action(&action, cx) {
            return;
        }
        if matches!(action, Action::Preview) {
            self.preview = !self.preview && self.pages[self.active].selection.len() == 1;
            cx.notify();
            return;
        }
        self.start_motion(&action);
        if matches!(
            action,
            Action::Quality(_)
                | Action::Accent(_)
                | Action::FolderIcon(..)
                | Action::Details
                | Action::Properties
                | Action::ToggleSidebar
                | Action::Language(_)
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
                Action::Language(language) => {
                    self.prefs.language = language;
                    language.apply();
                    cx.set_global(InterfaceLanguage(language));
                }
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
                Action::Quality(q) => self.prefs.quality = q,
                Action::Accent(color) => self.prefs.accent = color,
                Action::FolderIcon(ref path, index) => {
                    if index == 0 {
                        self.prefs.folder_icons.remove(path);
                    } else if path.to_str().is_some() {
                        self.prefs.folder_icons.insert(path.clone(), index);
                    }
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
                let _ = self.save.send(self.prefs.clone());
            }
            cx.notify();
            return;
        }
        if matches!(
            action,
            Action::Create
                | Action::NewFile
                | Action::Duplicate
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
        let sorting = matches!(action, Action::Sort(_) | Action::Reverse);
        let navigating = matches!(
            action,
            Action::Back | Action::Forward | Action::Up | Action::Open(_)
        );
        let page = &mut self.pages[self.active];
        let previous = page.tab.path.clone();
        match action {
            Action::Activate(path) => {
                self.activate(path, cx);
                cx.notify();
                return;
            }
            Action::CopyPath => {
                let text = if page.selection.len() > 1 {
                    self.selected_paths()
                        .iter()
                        .map(|path| path.to_string_lossy())
                        .collect::<Vec<_>>()
                        .join("\n")
                } else {
                    page.selected
                        .as_ref()
                        .unwrap_or(&page.tab.path)
                        .to_string_lossy()
                        .into_owned()
                };
                self.local_clipboard = false;
                self.clipboard = None;
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                self.message = tr("Copiado para a área de transferência").into();
            }
            Action::Favorite(path) => self.toggle_favorite(path),
            Action::Sort(key) => {
                page.reverse = page.sort == key && !page.reverse;
                page.sort = key;
            }
            Action::Hidden => {
                page.hidden = !page.hidden;
                if page.recursive {
                    page.reload();
                }
                if !page.hidden {
                    page.selection.retain(|path| {
                        !path
                            .file_name()
                            .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
                    });
                    if page
                        .selected
                        .as_ref()
                        .is_some_and(|path| !page.selection.contains(path))
                    {
                        page.selected = page.selection.iter().next().cloned();
                    }
                    page.anchor = page.selected.clone();
                    page.recount_selection();
                }
            }
            Action::Terminal => self.launch_terminal(previous.clone(), cx),
            Action::Reverse => page.reverse = !page.reverse,
            Action::ClearFilter => page.filter.clear(),
            Action::Back => page.tab.back(),
            Action::Forward => page.tab.forward(),
            Action::Up => page.tab.up(),
            Action::Refresh => page.reload(),
            Action::Open(path) if path == previous => page.reload(),
            Action::Open(path) => page.tab.navigate(path),
            Action::Edit(field) => {
                self.editing = Some(field);
                self.address = previous.display().to_string();
            }
            _ => {}
        }
        let page = &mut self.pages[self.active];
        if navigating && page.tab.path != previous {
            page.filter.clear();
            page.recursive = false;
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
        if sorting {
            self.scroll_to_selection();
        }
        cx.notify();
    }

    fn activate(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let entries = &self.pages[self.active].tab.listing.entries;
        if let Some(entry) = entries.iter().find(|item| item.path == path) {
            #[cfg(target_os = "linux")]
            if !entry.is_dir && self.linux.picker.is_some() {
                self.picker_command(linux::Cmd::Accept, cx);
                return;
            }
            let inside = self.pages[self.active].tab.listing.archive.is_some();
            if entry.is_dir || (!inside && rustfiles::archives::supported(&path)) {
                self.dispatch(Action::Open(path), cx);
            } else if inside {
                self.message = tr("Somente leitura. Extraia os itens primeiro.").into();
            } else {
                self.open_external(path, cx);
            }
        }
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(target_os = "linux")]
        {
            if self.picker_key(event, cx) {
                return;
            }
            if self.linux.panel && event.keystroke.key == "escape" {
                return self.linux_command(linux::Cmd::Close, cx);
            }
        }
        if self.archive_job.pending.is_some() {
            return self.password_key(event, cx);
        }
        let stroke = &event.keystroke;
        let key = stroke.key.as_str();
        let modifiers = stroke.modifiers;
        if self.editing.is_none() && key == "space" && event.is_held {
            return;
        }
        if self.preview {
            if matches!(key, "space" | "escape") {
                self.dispatch(Action::Preview, cx);
            } else if !matches!(key, "left" | "right") {
                self.direct_key(key, cx);
            } else if self.move_cursor(key, false) {
                cx.notify();
            }
            return;
        }
        if self.menu.is_some() {
            return self.menu_key(key, cx);
        }
        if self.editing.is_none()
            && !self.product.open
            && (key == "menu" || (modifiers.shift && key == "f10"))
        {
            return self.show_menu(window.mouse_position(), cx);
        }
        if key == "escape"
            && !self.product.open
            && !matches!(self.jobs.panel, transfers::Panel::Closed)
        {
            return self.job_command(transfers::Command::Close, cx);
        }
        if !self.picking() && self.product_key(event, cx) {
            return;
        }
        if modifiers.control && key == "h" && self.editing == Some(Field::Filter) {
            self.dispatch(Action::Hidden, cx);
            self.editing = Some(Field::Filter);
            return;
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
                (true, "n") => Some(Action::NewFile),
                (true, "d") => Some(Action::Duplicate),
                (true, "h") => Some(Action::Hidden),
                (false, "f4") => Some(Action::Terminal),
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
            (false, false, "f3") => Some(Action::Split),
            (false, false, "tab") if self.workspace.other.is_some() => Some(Action::OtherPane),
            (true, false, "t") if modifiers.shift => Some(Action::Reopen),
            (true, false, "w") if modifiers.shift => Some(Action::Detach(self.active)),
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
                Some(Field::Create | Field::NewFile | Field::Rename | Field::Trash)
            ) {
                return self.dispatch(Action::Confirm, cx);
            }
            match self.editing.take() {
                Some(Field::Create | Field::NewFile | Field::Rename | Field::Trash) => {
                    unreachable!()
                }
                Some(Field::Address) => {
                    #[cfg(target_os = "linux")]
                    if self.address.contains("://") && !self.address.starts_with("file://") {
                        let uri = std::mem::take(&mut self.address);
                        self.dispatch(Action::Linux(linux::Cmd::Connect(uri)), cx);
                        return;
                    }
                    let path = if self.address.starts_with("file://") {
                        let Some(path) = url::Url::parse(&self.address)
                            .ok()
                            .and_then(|u| u.to_file_path().ok())
                        else {
                            self.message = tr("URI inválida.").into();
                            cx.notify();
                            return;
                        };
                        path
                    } else {
                        self.pages[self.active].tab.path.join(&self.address)
                    };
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
        let input = if matches!(field, Field::Create | Field::NewFile | Field::Rename) {
            &mut self.draft
        } else if field == Field::Filter {
            &mut self.pages[self.active].filter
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
            let page = &mut self.pages[self.active];
            page.clear_selection();
            page.scroll = UniformListScrollHandle::new();
            self.filter_rows();
        }
        cx.notify();
    }
}

fn main() {
    let started = std::time::Instant::now();
    let argument = std::env::args_os().nth(1);
    #[cfg(target_os = "linux")]
    if let Some(flag @ ("--set-default" | "--restore-default")) =
        argument.as_deref().and_then(|s| s.to_str())
    {
        match linux::defaults::change(flag == "--restore-default") {
            Ok(status) => println!("{status}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1)
            }
        }
        return;
    }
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
    #[cfg(target_os = "linux")]
    let picker = argument
        .as_ref()
        .and_then(|s| s.to_str())
        .and_then(linux::picker::Picker::parse)
        .map(|mut picker| {
            picker.name = std::env::args_os()
                .nth(3)
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            picker
        });
    #[cfg(target_os = "linux")]
    let argument = if picker.is_some() {
        std::env::args_os().nth(2)
    } else {
        argument
    };
    let profiling = argument.as_deref() == Some(std::ffi::OsStr::new("--bench-ui"));
    let argument = if profiling {
        std::env::args_os().nth(2)
    } else {
        argument
    };
    if profiling && argument.is_none() {
        eprintln!("Uso: rustfiles --bench-ui PASTA");
        std::process::exit(2);
    }
    let start = argument.and_then(|path| {
        if path.as_encoded_bytes().starts_with(b"file://") {
            return url::Url::parse(path.to_str()?).ok()?.to_file_path().ok();
        }
        std::path::absolute(path).ok()
    });
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            #[cfg(target_os = "linux")]
            cx.set_app_identity("rustfiles", "Rustfiles");
            let bounds = Bounds::centered(None, size(px(1060.), px(680.)), cx);
            cx.open_window(
                WindowOptions {
                    #[cfg(target_os = "linux")]
                    app_id: Some("rustfiles".into()),
                    #[cfg(target_os = "linux")]
                    icon: crate::window_icon(),
                    window_background: WindowBackgroundAppearance::Blurred,
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |window, cx| {
                    cx.new(|cx| {
                        let restore = start.is_none();
                        let mut app = Explorer::new(window, cx, start);
                        #[cfg(target_os = "linux")]
                        {
                            app.linux.picker = picker;
                        }
                        if !profiling && !app.picking() {
                            app.install_session(restore, cx);
                        }
                        if profiling {
                            app.prefs = preferences::Preferences::default();
                            app.prefs.quality =
                                match std::env::var("RUSTFILES_BENCH_QUALITY").as_deref() {
                                    Ok("fast") => ui::design::Quality::Fast,
                                    Ok("high") => ui::design::Quality::High,
                                    _ => ui::design::Quality::Balanced,
                                };
                            app.pages[0].grid = false;
                            app.save = std::sync::mpsc::channel().0;
                            profile::Profile::start(started, window, cx);
                        }
                        app
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

#[cfg(target_os = "linux")]
fn window_icon() -> Option<std::sync::Arc<::image::RgbaImage>> {
    ::image::load_from_memory(include_bytes!("../assets/rustfiles.png"))
        .ok()
        .map(|image| std::sync::Arc::new(image.into_rgba8()))
}
