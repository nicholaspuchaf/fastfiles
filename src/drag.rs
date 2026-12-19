use super::*;
use crate::commands::{item_count, Transfer};
use std::cell::OnceCell;

struct Drag {
    source: PathBuf,
    paths: OnceCell<Vec<PathBuf>>,
}

struct Preview(usize);

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(0x303238))
            .text_color(rgb(0xffffff))
            .text_sm()
            .rounded_md()
            .p_2()
            .child(rustfiles::localized!(
                "{} · Copiar   Shift · Mover",
                "{} · Copy   Shift · Move",
                item_count(self.0)
            ))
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
        let entry = &self.pages[pane].tab.listing.entries[self.rows_for(pane)[row]];
        let view = cx.entity();
        let drag = Drag {
            source: entry.path.clone(),
            paths: OnceCell::new(),
        };
        let element = element.on_drag(drag, move |drag, _, _, cx| {
            // Capturar os caminhos uma única vez, quando o gesto começa.
            let paths = drag.paths.get_or_init(|| {
                let app = view.read(cx);
                let page = &app.pages[pane];
                if page.selection.contains(&drag.source) {
                    app.rows_for(pane)
                        .iter()
                        .map(|&i| &page.tab.listing.entries[i].path)
                        .filter(|path| page.selection.contains(*path))
                        .cloned()
                        .collect()
                } else {
                    vec![drag.source.clone()]
                }
            });
            cx.new(|_| Preview(paths.len()))
        });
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
        let highlight = self.style.selected;
        element
            .drag_over::<Drag>(move |style, _, _, _| style.bg(rgb(highlight)))
            .on_drop(cx.listener(move |app, drag: &Drag, window, cx| {
                cx.stop_propagation();
                let Some(paths) = drag.paths.get() else {
                    return;
                };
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
