use super::*;
use std::cell::OnceCell;

struct Drag {
    source: PathBuf,
    paths: OnceCell<Vec<PathBuf>>,
}

struct Preview(usize);

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().bg(rgb(0x303238)).text_color(rgb(0xffffff)).text_sm().rounded_md().p_2()
            .child(format!("{} · Copiar   Shift · Mover", item_count(self.0)))
    }
}

impl Explorer {
    pub(super) fn draggable(
        &self, element: Stateful<Div>, row: usize, cx: &mut Context<Self>
    ) -> Stateful<Div> {
        let entry = &self.pages[self.active].tab.listing.entries[self.visible[row]];
        let view = cx.entity();
        let drag = Drag { source: entry.path.clone(), paths: OnceCell::new() };
        let element = element.on_drag(drag, move |drag, _, _, cx| {
            // Capturar os caminhos uma única vez, quando o gesto começa.
            let paths = drag.paths.get_or_init(|| {
                let app = view.read(cx);
                let page = &app.pages[app.active];
                if page.selection.contains(&drag.source) {
                    app.selected_paths()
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
        &self, element: Stateful<Div>, folder: PathBuf, cx: &mut Context<Self>
    ) -> Stateful<Div> {
        let highlight = self.style.selected;
        element.drag_over::<Drag>(move |style, _, _, _| style.bg(rgb(highlight)))
            .on_drop(cx.listener(move |app, drag: &Drag, window, cx| {
                let Some(paths) = drag.paths.get() else { return };
                if paths.contains(&folder) {
                    app.message = "Escolha uma pasta fora da seleção.".into();
                } else if let Err(error) = app.transfer(paths, &folder, window.modifiers().shift, false, cx) {
                    app.message = error;
                }
                cx.notify();
            }))
    }
}
