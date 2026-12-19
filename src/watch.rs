use super::*;
use rustfiles::listing::Listing;
#[cfg(target_os = "linux")]
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};
use std::collections::HashMap;
#[cfg(target_os = "linux")]
use std::mem::MaybeUninit;
#[cfg(target_os = "linux")]
use std::os::fd::OwnedFd;
use std::time::Instant;

#[cfg(target_os = "linux")]
struct Watcher {
    fd: OwnedFd,
    watches: HashMap<PathBuf, i32>,
}

#[cfg(target_os = "linux")]
impl Watcher {
    fn new() -> rustix::io::Result<Self> {
        Ok(Self {
            fd: inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?,
            watches: HashMap::new(),
        })
    }

    fn changes(&mut self, paths: &HashSet<PathBuf>) -> HashSet<PathBuf> {
        let mut removed = HashSet::new();
        self.watches.retain(|path, id| {
            if paths.contains(path) {
                true
            } else {
                removed.insert(*id);
                false
            }
        });
        // Dois caminhos diferentes podem apontar para o mesmo diretório.
        for id in removed {
            if !self.watches.values().any(|&other| other == id) {
                let _ = inotify::remove_watch(&self.fd, id);
            }
        }
        let flags = WatchFlags::CREATE
            | WatchFlags::DELETE
            | WatchFlags::MOVE
            | WatchFlags::DELETE_SELF
            | WatchFlags::MOVE_SELF
            | WatchFlags::CLOSE_WRITE
            | WatchFlags::ATTRIB;
        for path in paths {
            if !self.watches.contains_key(path) {
                if let Ok(id) = inotify::add_watch(&self.fd, path, flags) {
                    self.watches.insert(path.clone(), id);
                }
            }
        }
        let mut changed = HashSet::new();
        let mut buffer = [MaybeUninit::uninit(); 8192];
        let mut events = inotify::Reader::new(&self.fd, &mut buffer);
        while let Ok(event) = events.next() {
            if event.events().contains(ReadFlags::QUEUE_OVERFLOW) {
                changed.extend(paths.iter().cloned());
            }
            for (path, &id) in &self.watches {
                if id == event.wd() {
                    changed.insert(path.clone());
                }
            }
            if event
                .events()
                .intersects(ReadFlags::IGNORED | ReadFlags::MOVE_SELF)
            {
                self.watches.retain(|_, id| *id != event.wd());
                let _ = inotify::remove_watch(&self.fd, event.wd());
            }
        }
        changed
    }
}

impl Page {
    fn replace_listing(&mut self, listing: Listing) {
        // Só trocar a lista quando estiver pronta evita zerar a rolagem.
        let had_selection = !self.selection.is_empty();
        if had_selection {
            let current: HashSet<_> = listing.entries.iter().map(|entry| &entry.path).collect();
            self.selection.retain(|path| current.contains(path));
            if self
                .selected
                .as_ref()
                .is_some_and(|path| !current.contains(path))
            {
                self.selected = self.selection.iter().next().cloned();
            }
            if self
                .anchor
                .as_ref()
                .is_some_and(|path| !current.contains(path))
            {
                self.anchor = self.selected.clone();
            }
        }
        self.tab.listing = listing;
        if had_selection {
            self.recount_selection();
        }
    }
}

#[derive(Default)]
struct Refresh {
    // Uma alteração durante a leitura agenda uma única leitura adicional.
    dirty: HashSet<PathBuf>,
    pending: HashMap<usize, (PathBuf, bool, bool, Listing)>,
}

impl Refresh {
    fn update(&mut self, app: &mut Explorer, paths: &HashSet<PathBuf>) -> bool {
        self.dirty.retain(|path| paths.contains(path));
        self.dirty.extend(app.changed_folders.drain());
        self.pending.retain(|&index, (path, recursive, hidden, _)| {
            let keep = app.pages.get(index).is_some_and(|page| {
                page.tab.path == *path
                    && page.recursive == *recursive
                    && page.hidden == *hidden
                    && !page.tab.listing.loading
            });
            if !keep && paths.contains(path) {
                self.dirty.insert(path.clone());
            }
            keep
        });
        if app.busy
            || app.menu.is_some()
            || matches!(app.editing, Some(Field::Rename | Field::Trash))
        {
            return false;
        }
        let mut redraw = false;
        let mut refresh_other = false;
        // Abas da mesma pasta recebem o mesmo evento. Aguardar todas evita
        // que uma aba em leitura reagende recargas nas demais a cada ciclo.
        let mut blocked: HashSet<_> = self
            .pending
            .values()
            .map(|(path, ..)| path.clone())
            .collect();
        for page in &app.pages {
            if page.tab.listing.loading {
                blocked.insert(page.tab.path.clone());
            }
        }
        for (index, page) in app.pages.iter_mut().enumerate() {
            let path = &page.tab.path;
            if self.dirty.contains(path) && !blocked.contains(path) {
                let mut listing = Listing::default();
                if page.recursive {
                    listing.search(path.clone(), page.hidden);
                } else {
                    listing.load(path.clone());
                }
                self.pending
                    .insert(index, (path.clone(), page.recursive, page.hidden, listing));
            }
            if let Some((.., listing)) = self.pending.get_mut(&index) {
                listing.poll();
                if !listing.loading && !page.tab.listing.loading {
                    page.replace_listing(std::mem::take(listing));
                    self.pending.remove(&index);
                    redraw |= index == app.active;
                    refresh_other |= app.workspace.other == Some(index);
                }
            }
        }
        self.dirty.retain(|path| blocked.contains(path));
        if redraw {
            app.filter_rows();
        }
        if refresh_other {
            app.refresh_other_pane();
        }
        redraw || refresh_other
    }
}

impl Explorer {
    pub(super) fn start_monitor(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |view, cx| {
            let mut watcher = Watcher::new().ok();
            let mut refresh = Refresh::default();
            let mut next_volume_check = Instant::now();
            loop {
                let Ok(paths) = view.read_with(cx, |app, _| {
                    app.pages
                        .iter()
                        .map(|page| page.tab.path.clone())
                        .collect::<HashSet<_>>()
                }) else {
                    break;
                };
                let check_volumes = Instant::now() >= next_volume_check;
                if check_volumes {
                    next_volume_check = Instant::now() + Duration::from_secs(2);
                }
                // O registro de um caminho em disco remoto também pode bloquear.
                let (next, paths, changes, volumes) = cx
                    .background_executor()
                    .spawn(async move {
                        let changes = watcher
                            .as_mut()
                            .map(|watch| watch.changes(&paths))
                            .unwrap_or_default();
                        let volumes = if check_volumes {
                            volumes::mounted().ok()
                        } else {
                            None
                        };
                        (watcher, paths, changes, volumes)
                    })
                    .await;
                watcher = next;
                refresh.dirty.extend(changes);
                if view
                    .update(cx, |app, cx| {
                        let mut redraw = refresh.update(app, &paths);
                        if let Some(volumes) = volumes {
                            if app.volumes != volumes {
                                app.volumes = volumes;
                                redraw = true;
                            }
                        }
                        if redraw {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(220))
                    .await;
            }
        })
        .detach();
    }
}

#[cfg(target_os = "linux")]
#[cfg(test)]
mod tests {
    use super::{HashSet, Listing, Page, Watcher};
    use rustfiles::listing::Entry;
    use std::fs;

    #[test]
    fn events_are_grouped_and_closed_tabs_are_removed() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().to_owned();
        let paths = HashSet::from([path.clone()]);
        let mut watcher = Watcher::new().unwrap();
        assert!(watcher.changes(&paths).is_empty());
        fs::write(path.join("one"), "1").unwrap();
        fs::write(path.join("two"), "2").unwrap();
        assert_eq!(watcher.changes(&paths), paths);
        assert!(watcher.changes(&paths).is_empty());
        assert!(watcher.changes(&HashSet::new()).is_empty());
        assert!(watcher.watches.is_empty());
    }

    #[cfg(feature = "screenshot")]
    #[gpui::test]
    fn new_and_duplicate_refresh_only_the_affected_tab(cx: &mut gpui::TestAppContext) {
        use super::{Explorer, Refresh};
        use std::time::{Duration, Instant};

        let root = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let paths = HashSet::from([root.path().to_owned(), other.path().to_owned()]);
        fs::write(other.path().join("keep"), b"saved").unwrap();
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(root.path().into()));
            app.prefs = Default::default();
            app.save = std::sync::mpsc::channel().0;
            app.pages.push(Page::new(other.path().into(), false));
            for page in &mut app.pages {
                let deadline = Instant::now() + Duration::from_secs(5);
                while page.tab.listing.loading {
                    assert!(Instant::now() < deadline);
                    page.tab.listing.poll();
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
            app.pages[1].include_entry(0);
            app.filter_rows();
            app
        });
        let mut refresh = Refresh::default();
        for (keys, count) in [("ctrl-n a enter", 1), ("ctrl-a ctrl-d", 2)] {
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                let updated = view.update(cx, |app, _| refresh.update(app, &paths));
                if updated {
                    break;
                }
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(1));
            }
            assert_eq!(view.read_with(cx, |app, _| app.visible.len()), count);
            assert_eq!(view.read_with(cx, |app, _| app.pages[1].selection_bytes), 5);
        }
        assert!(root.path().join("a (cópia)").exists());
    }

    #[test]
    fn refresh_preserves_surviving_selection() {
        let root = tempfile::tempdir().unwrap();
        let mut page = Page::new(root.path().into(), false);
        let kept = root.path().join("kept");
        let removed = root.path().join("removed");
        page.selection = HashSet::from([kept.clone(), removed.clone()]);
        page.selected = Some(removed.clone());
        page.anchor = Some(removed);
        let mut listing = Listing::default();
        listing.entries.push(Entry {
            path: kept.clone(),
            name: "kept".to_owned(),
            is_dir: false,
            size: 0,
            modified: None,
        });
        page.replace_listing(listing);
        assert_eq!(page.selection, HashSet::from([kept.clone()]));
        assert_eq!(page.selected.as_ref(), Some(&kept));
        assert_eq!(page.anchor.as_ref(), Some(&kept));
    }
}

#[cfg(not(target_os = "linux"))]
struct Watcher(HashMap<PathBuf, Option<std::time::SystemTime>>);
#[cfg(not(target_os = "linux"))]
impl Watcher {
    fn new() -> std::io::Result<Self> {
        Ok(Self(HashMap::new()))
    }
    fn changes(&mut self, paths: &HashSet<PathBuf>) -> HashSet<PathBuf> {
        self.0.retain(|p, _| paths.contains(p));
        paths
            .iter()
            .filter(|p| {
                let modified = std::fs::metadata(p).and_then(|m| m.modified()).ok();
                self.0
                    .insert((*p).clone(), modified)
                    .is_some_and(|last| last != modified)
            })
            .cloned()
            .collect()
    }
}
