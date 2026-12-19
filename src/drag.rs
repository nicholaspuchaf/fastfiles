use super::*;
use crate::commands::{item_count, Transfer};
use std::cell::OnceCell;

struct Drag {
    archive: Option<(PathBuf, bool)>,
    source: PathBuf,
    is_dir: bool,
    directories: OnceCell<HashSet<PathBuf>>,
    paths: OnceCell<Vec<PathBuf>>,
}

#[cfg(target_os = "linux")]
impl Drag {
    fn external_payload(&self) -> Option<ExternalDragPayload> {
        if self.archive.is_some() {
            return None;
        }
        let folders = self.directories.get()?;
        let paths = self
            .paths
            .get()?
            .iter()
            .map(|path| (path.clone(), folders.contains(path)));
        Some(ExternalDragPayload::Files(FileDragPaths::new(paths)))
    }
}

struct Preview(usize, bool);

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(0x303238))
            .text_color(rgb(0xffffff))
            .text_sm()
            .rounded_md()
            .p_2()
            .child(if self.1 {
                rustfiles::localized!("{} · Extrair", "{} · Extract", item_count(self.0))
            } else {
                rustfiles::localized!(
                    "{} · Copiar   Shift · Mover",
                    "{} · Copy   Shift · Move",
                    item_count(self.0)
                )
            })
    }
}

impl Explorer {
    pub(super) fn draggable(
        &self,
        element: Stateful<Div>,
        pane: usize,
        row: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if self.picking() {
            return element;
        }
        let entry = &self.pages[pane].tab.listing.entries[self.rows_for(pane)[row]];
        let view = cx.entity();
        let drag = Drag {
            archive: self.pages[pane].tab.listing.archive.clone(),
            source: entry.path.clone(),
            is_dir: entry.is_dir,
            directories: OnceCell::new(),
            paths: OnceCell::new(),
        };
        let element = element.on_drag(drag, move |drag, _, _, cx| {
            // Capturar os caminhos uma única vez, quando o gesto começa.
            let paths = drag.paths.get_or_init(|| {
                let app = view.read(cx);
                let page = &app.pages[pane];
                let mut directories = HashSet::new();
                let paths = if page.selection.len() > 1 && page.selection.contains(&drag.source) {
                    app.rows_for(pane)
                        .iter()
                        .map(|&i| &page.tab.listing.entries[i])
                        .filter(|item| page.selection.contains(&item.path))
                        .map(|item| {
                            if item.is_dir {
                                directories.insert(item.path.clone());
                            }
                            item.path.clone()
                        })
                        .collect()
                } else {
                    if drag.is_dir {
                        directories.insert(drag.source.clone());
                    }
                    vec![drag.source.clone()]
                };
                drag.directories.get_or_init(|| directories);
                paths
            });
            cx.new(|_| Preview(paths.len(), drag.archive.is_some()))
        });
        #[cfg(target_os = "linux")]
        let element = element.external_drag_payload(|drag: &Drag, _, _| drag.external_payload());
        if entry.is_dir {
            self.drop_target(element, entry.path.clone(), cx)
        } else {
            element
        }
    }

    pub(super) fn drop_target(
        &self,
        element: Stateful<Div>,
        folder: PathBuf,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if self.picking() {
            return element;
        }
        let highlight = self.style.selected;
        #[cfg(target_os = "linux")]
        let element = {
            let dest = folder.clone();
            element
                .drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(rgb(highlight)))
                .on_drop(cx.listener(move |app, external: &ExternalPaths, _, cx| {
                    cx.stop_propagation();
                    let paths = external.paths();
                    if app
                        .pages
                        .iter()
                        .filter_map(|p| p.tab.listing.archive.as_ref())
                        .any(|(root, _)| dest.starts_with(root))
                    {
                        app.message = tr("Somente leitura. Extraia os itens primeiro.").into();
                    } else if paths.is_empty()
                        || paths.iter().any(|p| {
                            !p.is_absolute()
                                || p.file_name().is_none()
                                || p.components().any(|c| c == std::path::Component::ParentDir)
                        })
                    {
                        app.message = tr("Somente arquivos locais são aceitos.").into();
                    } else if let Err(error) = app.transfer(paths, &dest, Transfer::Copy, cx) {
                        app.message = error
                    }
                    cx.notify();
                }))
        };
        element
            .drag_over::<Drag>(move |style, _, _, _| style.bg(rgb(highlight)))
            .on_drop(cx.listener(move |app, drag: &Drag, window, cx| {
                cx.stop_propagation();
                let Some(paths) = drag.paths.get() else {
                    return;
                };
                if app
                    .pages
                    .iter()
                    .filter_map(|p| p.tab.listing.archive.as_ref())
                    .any(|(root, _)| folder.starts_with(root))
                {
                    app.message = tr("Somente leitura. Extraia os itens primeiro.").into();
                    cx.notify();
                    return;
                }
                if let Some((root, encrypted)) = &drag.archive {
                    return app.extract_drag(
                        root.clone(),
                        *encrypted,
                        paths.clone(),
                        folder.clone(),
                        cx,
                    );
                }
                let mode = if window.modifiers().shift {
                    Transfer::Move
                } else {
                    Transfer::Copy
                };
                if let Err(error) = app.transfer(paths, &folder, mode, cx) {
                    app.message = error;
                }
                cx.notify();
            }))
    }
}

#[cfg(all(target_os = "linux", test, feature = "screenshot"))]
mod tests {
    use crate::{preferences, Explorer};
    use gpui::{point, px, size, ExternalPaths, FileDropEvent};
    #[test]
    fn outgoing_drag_preserves_folder_flags_and_blocks_virtual_paths() {
        let dir = std::path::PathBuf::from("/folder");
        let file = dir.join("a");
        let mut drag = super::Drag {
            source: dir.clone(),
            is_dir: true,
            archive: None,
            paths: vec![dir.clone(), file.clone()].into(),
            directories: std::collections::HashSet::from([dir.clone()]).into(),
        };
        let gpui::ExternalDragPayload::Files(paths) = drag.external_payload().unwrap();
        assert_eq!(paths.entries(), [(dir, true), (file, false)]);
        drag.archive = Some(("/example.zip".into(), false));
        assert!(drag.external_payload().is_none());
    }

    #[gpui::test]
    fn external_drop_copies_after_submit_only(cx: &mut gpui::TestAppContext) {
        let src = tempfile::tempdir().unwrap();
        let dest = tempfile::tempdir().unwrap();
        let path = src.path().join("from app.txt");
        std::fs::write(&path, b"data").unwrap();
        let (_, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(dest.path().into()));
            app.prefs = preferences::Preferences {
                reduce_motion: true,
                ..Default::default()
            };
            app
        });
        cx.simulate_resize(size(px(1060.), px(680.)));
        cx.run_until_parked();
        let position = point(px(420.), px(300.));
        let enter = || FileDropEvent::Entered {
            position,
            paths: ExternalPaths([path.clone()].into_iter().collect()),
        };
        cx.simulate_event(enter());
        cx.simulate_event(FileDropEvent::Exited);
        cx.run_until_parked();
        let output = dest.path().join("from app.txt");
        assert!(!output.exists());
        cx.simulate_event(enter());
        cx.simulate_event(FileDropEvent::Pending { position });
        cx.simulate_event(FileDropEvent::Submit { position });
        cx.run_until_parked();
        assert_eq!(std::fs::read(output).unwrap(), b"data");
        assert!(path.exists());
    }
}
