use super::*;
use rustfiles::locale::tr;

struct TabDrag(usize);

struct FloatingTab(String);

impl Render for FloatingTab {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(0x303238))
            .text_color(rgb(0xffffff))
            .rounded_md()
            .px_3()
            .py_1()
            .child(self.0.clone())
    }
}

impl Explorer {
    pub(super) fn tab_handle(
        &self,
        index: usize,
        name: String,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let c = self.style;
        let title = name.clone();
        let handle = self
            .control(("tab", index), Action::Switch(index), true, cx)
            .justify_start()
            .pl_2()
            .flex_1()
            .min_w_0()
            .child(glyph(icon!("folder"), 16.).text_color(rgb(c.accent)))
            .child(div().truncate().child(name))
            .on_drag(TabDrag(index), move |_, _, _, cx| {
                cx.new(|_| FloatingTab(title.clone()))
            })
            .drag_over::<TabDrag>(move |s, _, _, _| s.bg(rgb(c.hover)))
            .on_drop(cx.listener(move |app, drag: &TabDrag, _, cx| {
                app.move_tab(drag.0, index);
                cx.notify();
            }));
        self.drop_target(handle, self.pages[index].tab.path.clone(), cx)
    }

    pub(super) fn detach_target(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let c = self.style;
        self.tool(
            tr("Destacar aba · Ctrl+Shift+W"),
            icon!("external-link"),
            Action::Detach(self.active),
            true,
            cx,
        )
        .drag_over::<TabDrag>(move |s, _, _, _| s.bg(rgb(c.selected)))
        .on_drop(cx.listener(|app, drag: &TabDrag, _, cx| {
            app.dispatch(Action::Detach(drag.0), cx);
        }))
    }

    pub(super) fn pane_widths(&self, width: f32) -> (f32, f32) {
        // Duas margens de 8 px, uma delas também serve de alça do divisor.
        let available = (width - self.layout.sidebar - 16.).max(0.);
        let left = (available * self.workspace.left_fraction).round();
        if self.workspace.active_right {
            (available - left, left)
        } else {
            (left, available - left)
        }
    }

    pub(super) fn pane_title(&self, pane: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let path = &self.pages[pane].tab.path;
        let c = self.style;
        let color = if pane == self.active {
            c.accent
        } else {
            c.secondary
        };
        self.drop_target(
            self.control(("pane-path", pane), Action::Switch(pane), true, cx)
                .justify_start()
                .px_3()
                .h(px(36.))
                .flex_shrink_0()
                .text_color(rgb(color))
                .child(glyph(icon!("folder"), 16.).text_color(rgb(color)))
                .child(
                    div()
                        .truncate()
                        .text_ellipsis_start()
                        .child(path.display().to_string()),
                ),
            path.clone(),
            cx,
        )
    }

    pub(super) fn pane_list(
        &self,
        pane: usize,
        columns: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let page = &self.pages[pane];
        let count = self.rows_for(pane).len();
        let list = uniform_list(
            ("files", pane),
            count.div_ceil(columns),
            cx.processor(move |app, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|row| app.file_row(pane, columns, row, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&page.scroll)
        .flex_1();
        let body = div()
            .id(("surface", pane))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .relative()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |app, event: &MouseDownEvent, window, cx| {
                    if app.active != pane {
                        app.dispatch(Action::Switch(pane), cx);
                    }
                    app.begin_selection(event, window, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |app, event: &MouseDownEvent, _, cx| {
                    if app.active != pane {
                        app.dispatch(Action::Switch(pane), cx);
                    }
                    app.pages[pane].clear_selection();
                    app.show_radial(event.position, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |app, event: &MouseDownEvent, _, cx| {
                    if app.active != pane {
                        app.dispatch(Action::Switch(pane), cx);
                    }
                    app.pages[pane].clear_selection();
                    app.show_menu(event.position, cx);
                }),
            )
            .when(page.grid && !self.preview && self.menu.is_none(), |body| {
                body.child(self.zoom_listener(cx))
            })
            .child(list);
        self.drop_target(body, page.tab.path.clone(), cx)
    }

    pub(super) fn secondary_pane(&self, pane: usize, width: f32, cx: &mut Context<Self>) -> Div {
        let page = &self.pages[pane];
        let c = self.style;
        let status = if let Some(error) = &page.tab.listing.error {
            error.clone()
        } else if page.tab.listing.loading {
            tr("Carregando…").into()
        } else {
            match self.workspace.other_rows.len() {
                0 => tr("Pasta vazia").into(),
                1 => "1 item".into(),
                n => rustfiles::localized!("{n} itens", "{n} items"),
            }
        };
        let columns = if page.grid {
            (((width - 18.) / (self.layout.tile_height + 6.)) as usize).max(1)
        } else {
            1
        };
        div()
            .flex()
            .flex_col()
            .w(px(width))
            .flex_shrink_0()
            .mb_2()
            .mr_2()
            .overflow_hidden()
            .rounded_lg()
            .border_1()
            .border_color(rgb(c.border))
            .bg(c.panel(self.prefs.flat()))
            .child(self.pane_title(pane, cx))
            .when(!page.grid, |panel| {
                panel.child(
                    bar(32.)
                        .px_3()
                        .text_size(px(META))
                        .text_color(rgb(c.secondary))
                        .border_b_1()
                        .border_color(rgb(c.border))
                        .child(div().flex_1().truncate().child(tr("Nome")))
                        .when(!self.workspace.hide_sizes, |h| h.child(tr("Tamanho"))),
                )
            })
            .child(self.pane_list(pane, columns, cx))
            .child(
                bar(28.)
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .text_size(px(11.))
                    .text_color(rgb(c.secondary))
                    .child(div().truncate().child(status)),
            )
    }

    pub(super) fn divider(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let color = self.style.accent;
        div()
            .id("divider")
            .w(px(8.))
            .ml(px(-8.))
            .mb_2()
            .rounded_sm()
            .cursor_col_resize()
            .flex_shrink_0()
            .hover(move |style| style.bg(rgb(color).alpha(0.45)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, _, _, cx| {
                    app.workspace.dragging_divider = true;
                    cx.notify();
                }),
            )
    }
}
