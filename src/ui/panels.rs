use super::*;

pub(crate) struct Menu {
    pub position: Point<Pixels>,
    pub current: usize,
    items: Vec<(&'static str, &'static [u8], Action)>,
}

impl Explorer {
    pub(crate) fn show_menu(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.editing = None;
        let page = &self.pages[self.active];
        let mut items = Vec::new();
        if let Some(path) = &page.selected {
            items.push((
                "Abrir",
                icon!("external-link"),
                Action::Activate(path.clone()),
            ));
            if !self.busy {
                items.extend([
                    ("Recortar", icon!("scissors"), Action::Cut),
                    ("Copiar", icon!("copy"), Action::Copy),
                    ("Renomear", icon!("pencil"), Action::Rename),
                    ("Enviar à lixeira", icon!("trash-2"), Action::Trash),
                ]);
            }
        } else {
            items.push(("Atualizar", icon!("refresh-cw"), Action::Refresh));
            if !self.busy {
                items.push(("Nova pasta", icon!("circle-plus"), Action::Create));
                if self.clipboard.is_some() {
                    items.push(("Colar", icon!("clipboard-paste"), Action::Paste));
                }
            }
        }
        items.push(("Copiar caminho", icon!("link"), Action::CopyPath));
        items.push(("Propriedades", icon!("info"), Action::Properties));
        self.menu = Some(Menu {
            position,
            current: 0,
            items,
        });
        cx.notify();
    }

    pub(crate) fn menu_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(menu) = &mut self.menu else { return };
        let length = menu.items.len();
        match key {
            "down" => menu.current = (menu.current + 1) % length,
            "up" => menu.current = (menu.current + length - 1) % length,
            "enter" => {
                let action = menu.items[menu.current].2.clone();
                self.dispatch(action, cx);
            }
            "escape" => self.menu = None,
            _ => return,
        }
        cx.notify();
    }

    pub(super) fn context_menu(
        &self,
        menu: &Menu,
        height: Pixels,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let c = self.style;
        let mut panel = div()
            .id("context-menu")
            .occlude()
            .w(px(226.))
            .max_h(height - px(16.))
            .overflow_y_scroll()
            .bg(rgb(c.surface))
            .border_1()
            .border_color(rgb(c.border))
            .rounded_lg()
            .shadow_lg()
            .p_1()
            .on_mouse_down_out(cx.listener(|app, _, _, cx| {
                app.menu = None;
                cx.notify();
            }));
        for (i, (name, icon, action)) in menu.items.iter().enumerate() {
            panel = panel.child(
                self.control(("command", i), action.clone(), true, cx)
                    .justify_start()
                    .px_2()
                    .when(i == menu.current, |b| b.bg(rgb(c.selected)))
                    .child(glyph(icon, 16.).text_color(rgb(c.secondary)))
                    .child(*name),
            );
        }
        deferred(
            anchored()
                .position(menu.position)
                .snap_to_window_with_margin(px(6.))
                .child(panel),
        )
        .with_priority(1)
    }

    pub(super) fn details_panel(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        let page = &self.pages[self.active];
        let item = page.selected.as_ref().and_then(|path| {
            page.tab
                .listing
                .entries
                .iter()
                .find(|item| item.path == *path)
        });
        let path = item.map_or(&page.tab.path, |item| &item.path);
        let folder = item.is_none_or(|item| item.is_dir);
        let title = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        let mut body = div()
            .id("details-content")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px_3()
            .child(
                div()
                    .flex()
                    .justify_center()
                    .py_4()
                    .child(item_icon(path, folder, 76.)),
            )
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_center()
                    .pb_4()
                    .child(title),
            );
        let mut values = vec![(
            "Tipo",
            if folder {
                "Pasta".into()
            } else {
                path.extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_uppercase()
            },
        )];
        if let Some(item) = item {
            if !folder {
                values.push(("Tamanho", file_size(item.size)));
            }
            if let Some(date) = item.modified {
                values.push((
                    "Modificado",
                    DateTime::<Local>::from(date)
                        .format("%d/%m/%Y %H:%M")
                        .to_string(),
                ));
            }
        } else {
            values.push(("Itens", page.tab.listing.entries.len().to_string()));
        }
        values.push(("Caminho", path.display().to_string()));
        for (key, value) in values {
            body = body
                .child(
                    div()
                        .text_size(px(META))
                        .text_color(rgb(c.secondary))
                        .child(key),
                )
                .child(div().pb_3().child(value));
        }
        body = body.child(self.button(
            "copy-path",
            "Copiar caminho".into(),
            Action::CopyPath,
            true,
            cx,
        ));
        div()
            .flex()
            .flex_col()
            .w(px(280.))
            .flex_shrink_0()
            .bg(rgb(c.surface))
            .border_l_1()
            .border_color(rgb(c.border))
            .child(
                bar(40.)
                    .child("Detalhes")
                    .child(div().flex_1())
                    .child(self.tool("Fechar detalhes", icon!("x"), Action::Details, true, cx)),
            )
            .child(body)
    }
}
