use super::*;
use rustfiles::locale::tr;

impl Explorer {
    pub(crate) fn toggle_favorite(&mut self, path: PathBuf) {
        let favorites = &mut self.prefs.favorites;
        if let Some(i) = favorites.iter().position(|p| p == &path) {
            favorites.remove(i);
        } else if path.to_str().is_some() {
            favorites.push(path);
        } else {
            self.message = tr("O caminho precisa ser UTF-8 para salvar o favorito").into();
            return;
        }
        let _ = self.save.send(self.prefs.clone());
    }

    pub(super) fn favorites(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        let rail = self.layout.rail;
        let current = &self.pages[self.active].tab.path;
        let pinned = self.prefs.favorites.contains(current);
        let (label, shape) = if pinned {
            (tr("Desafixar pasta atual"), icon!("check"))
        } else {
            (tr("Fixar pasta atual"), icon!("plus"))
        };
        let mut section = div().mt_2().child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(c.secondary))
                .when(!rail, |row| {
                    row.child(
                        div()
                            .pl_2()
                            .flex_1()
                            .text_size(px(META))
                            .child(tr("Favoritos")),
                    )
                })
                .when(!self.picking(), |row| {
                    row.child(self.tool(label, shape, Action::Favorite(current.clone()), true, cx))
                }),
        );
        for (i, path) in self.prefs.favorites.iter().enumerate() {
            let name = path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned();
            let hint = path.display().to_string();
            let open = self
                .control(("favorite", i), Action::Open(path.clone()), true, cx)
                .flex_1()
                .min_w_0()
                .child(glyph(icon!("folder"), 18.).text_color(rgb(c.accent)))
                .when(!rail, |b| {
                    b.px_2().justify_start().child(div().truncate().child(name))
                })
                .tooltip(move |_, cx| cx.new(|_| Hint(hint.clone(), c)).into());
            let mut row = div()
                .flex()
                .items_center()
                .rounded_md()
                .when(path == current, |row| row.bg(rgb(c.selected)))
                .child(self.drop_target(open, path.clone(), cx));
            if !rail && !self.picking() {
                if i > 0 {
                    row = row.child(
                        div()
                            .id(("raise", i))
                            .p_1()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(move |b| b.bg(rgb(c.hover)))
                            .child(glyph(icon!("arrow-up"), 14.).text_color(rgb(c.secondary)))
                            .tooltip(move |_, cx| {
                                cx.new(|_| Hint(tr("Mover para cima").into(), c)).into()
                            })
                            .on_click(cx.listener(move |app, _, _, cx| {
                                app.prefs.favorites.swap(i, i - 1);
                                let _ = app.save.send(app.prefs.clone());
                                cx.notify();
                            })),
                    );
                }
                row = row.child(
                    self.control(("unpin", i), Action::Favorite(path.clone()), true, cx)
                        .w(px(22.))
                        .child(glyph(icon!("x"), 14.).text_color(rgb(c.secondary)))
                        .tooltip(move |_, cx| cx.new(|_| Hint(tr("Desafixar").into(), c)).into()),
                );
            }
            section = section.child(row);
        }
        section
    }

    pub(super) fn volume_shortcuts(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        let rail = self.layout.rail;
        let mut section = div().when(!rail && !self.volumes.is_empty(), |panel| {
            panel.child(
                div()
                    .p_2()
                    .text_size(px(META))
                    .text_color(rgb(c.secondary))
                    .child("Volumes"),
            )
        });
        for (index, volume) in self.volumes.iter().enumerate() {
            let kind = if volume.removable {
                tr("Removível")
            } else {
                "Volume"
            };
            let hint = format!("{kind} · {}", volume.path.display());
            let button = self
                .control(
                    ("volume", index),
                    Action::Open(volume.path.clone()),
                    true,
                    cx,
                )
                .when(volume.path == self.pages[self.active].tab.path, |row| {
                    row.bg(rgb(c.selected))
                })
                .child(glyph(icon!("hard-drive"), 18.).text_color(rgb(c.accent)))
                .when(!rail, |row| {
                    row.justify_start()
                        .px_2()
                        .child(div().truncate().child(volume.name.clone()))
                })
                .tooltip(move |_, cx| cx.new(|_| Hint(hint.clone(), c)).into());
            section = section.child(self.drop_target(button, volume.path.clone(), cx));
        }
        section
    }
}
