use super::*;
use rustfiles::locale::tr;

impl Explorer {
    pub(crate) fn columns(&self) -> usize {
        if self.pages[self.active].grid {
            self.layout.grid_columns.max(1)
        } else {
            1
        }
    }

    pub(crate) fn scroll_to_selection(&self) {
        let page = &self.pages[self.active];
        if let Some(index) = page.position(&self.visible, page.selected.as_ref()) {
            page.scroll
                .scroll_to_item(index / self.columns(), ScrollStrategy::Nearest);
        }
    }

    // A lista virtualiza linhas inteiras, mesmo quando a última tem espaços vazios.
    pub(super) fn file_row(
        &mut self,
        pane: usize,
        columns: usize,
        row: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        if !self.pages[pane].grid {
            // Uma faixa livre em cada borda permite iniciar a seleção sem arrastar um arquivo.
            return div().w_full().px(px(10.)).child(self.row(pane, row, cx));
        }

        let mut line = div()
            .flex()
            .w_full()
            .h(px(self.layout.tile_height))
            .px_2()
            .py_1()
            .gap_2();
        for index in row * columns..(row + 1) * columns {
            if index < self.rows_for(pane).len() {
                line = line.child(self.tile(pane, index, cx));
            } else {
                line = line.child(div().flex_1());
            }
        }
        line
    }

    fn tile(&mut self, pane: usize, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let entry = self.pages[pane].tab.listing.entries[self.rows_for(pane)[index]].clone();
        let content = self.thumbnail(&entry, cx).unwrap_or_else(|| {
            self.item_icon(&entry.path, entry.is_dir, self.layout.tile_height - 60.)
                .into_any_element()
        });
        let selected = self.pages[pane].selection.contains(&entry.path);
        let c = self.style;
        let name = entry.name;
        let color = self.prefs.tags.get(&entry.path);
        let git = self.product.git.get(&entry.path);
        self.file_control(pane, index, cx)
            .when_some(color, |tile, color| {
                tile.child(
                    div()
                        .absolute()
                        .left_2()
                        .top_2()
                        .rounded_full()
                        .bg(rgb(*color))
                        .size(px(10.)),
                )
            })
            .when_some(git, |tile, status| {
                tile.child(
                    div()
                        .absolute()
                        .left_2()
                        .bottom_8()
                        .bg(rgb(c.surface))
                        .text_color(rgb(c.accent))
                        .child(status.clone()),
                )
            })
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .justify_center()
            .rounded_lg()
            .px_2()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .max_w(px(self.layout.tile_height - 14.))
                    .h(px(self.layout.tile_height - 48.))
                    .overflow_hidden()
                    .rounded_md()
                    .child(content),
            )
            .child(div().w_full().text_center().truncate().child(name.clone()))
            .tooltip(move |_, cx| cx.new(|_| Hint(name.clone(), c)).into())
            .when(selected, |tile| {
                tile.child(
                    div()
                        .absolute()
                        .top_1()
                        .right_1()
                        .size(px(17.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(rgb(c.accent))
                        .child(glyph(icon!("check"), 13.).text_color(rgb(c.window))),
                )
            })
    }

    // Lista e grade compartilham os mesmos gestos e destinos de arraste.
    fn file_control(&self, pane: usize, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let page = &self.pages[pane];
        let path = page.tab.listing.entries[self.rows_for(pane)[index]]
            .path
            .clone();
        let selected = page.selection.contains(&path);
        let focused = page.selected.as_ref() == Some(&path);
        let c = self.style;
        let control = div()
            .id(("file", index))
            .relative()
            .flex()
            .items_center()
            .border_1()
            .border_color(transparent_black())
            .when(selected, |el| el.bg(rgb(c.selected)))
            .when(focused, |el| el.border_color(rgb(c.accent).alpha(0.65)))
            .when(!selected, |el| el.hover(move |el| el.bg(rgb(c.hover))))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |app, event: &MouseDownEvent, _, cx| {
                    if app.active != pane {
                        app.dispatch(Action::Switch(pane), cx);
                    }
                    cx.stop_propagation();
                    if !selected {
                        app.select(index, false, false);
                    }
                    app.show_radial(event.position, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |app, event: &MouseDownEvent, _, cx| {
                    if app.active != pane {
                        app.dispatch(Action::Switch(pane), cx);
                    }
                    cx.stop_propagation();
                    if !selected {
                        app.select(index, false, false);
                    }
                    app.show_menu(event.position, cx);
                }),
            )
            .on_click(cx.listener(move |app, event: &ClickEvent, _, cx| {
                if app.active != pane {
                    app.dispatch(Action::Switch(pane), cx);
                }
                let keys = event.modifiers();
                app.menu = None;
                app.select(index, keys.control, keys.shift);
                if event.click_count() == 2 && !keys.control && !keys.shift {
                    app.activate(path.clone(), cx);
                }
                cx.notify();
            }));
        self.draggable(self.animate_item(control, pane, index), pane, index, cx)
    }
    fn row(&self, pane: usize, row: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let page = &self.pages[pane];
        let item = &page.tab.listing.entries[self.rows_for(pane)[row]];
        let path = item.path.clone();
        let modified = || {
            item.modified
                .map(|date| {
                    DateTime::<Local>::from(date)
                        .format("%d/%m/%Y %H:%M")
                        .to_string()
                })
                .unwrap_or_else(|| "—".into())
        };
        let kind = if item.is_dir {
            tr("Pasta")
        } else {
            path.extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or(tr("Arquivo"))
        };
        let size = if item.is_dir {
            "—".into()
        } else {
            file_size(item.size)
        };
        self.file_control(pane, row, cx)
            .w_full()
            .gap_1()
            .px(px(2.))
            .h(px(ROW_HEIGHTS[self.prefs.density]))
            .rounded_sm()
            .child(self.item_icon(
                &path,
                item.is_dir,
                if self.prefs.density == 1 { 17. } else { 20. },
            ))
            .when_some(self.prefs.tags.get(&path), |r, color| {
                r.child(div().size(px(9.)).rounded_full().bg(rgb(*color)))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(if page.recursive {
                        path.strip_prefix(&page.tab.path)
                            .unwrap_or(&path)
                            .display()
                            .to_string()
                    } else {
                        item.name.clone()
                    }),
            )
            .when_some(self.product.git.get(&path), |r, s| {
                r.child(div().text_color(rgb(self.style.accent)).child(s.clone()))
            })
            .when(self.layout.date, |row| {
                row.child(self.cell(modified(), self.prefs.widths.date))
            })
            .when(self.layout.kind, |row| {
                row.child(self.cell(kind.into(), self.prefs.widths.kind))
            })
            .when(!self.workspace.hide_sizes, |row| {
                row.child(self.cell(size, self.prefs.widths.size).text_right())
            })
    }
}
