use super::*;
use chrono::{DateTime, Local};
use gpui::{div, uniform_list};

pub(crate) mod design;
use design::*;
mod icons;
use icons::item_icon;
pub(crate) mod panels;

fn file_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    for unit in ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        value /= 1024.;
        if value < 1024. {
            return format!("{value:.1} {unit}").replace('.', ",");
        }
    }
    format!("{bytes} B")
}

fn bar(height: f32) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(height))
        .flex_shrink_0()
        .px_2()
        .gap_1()
}

struct Hint(String, Palette);
impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(self.1.surface))
            .text_color(rgb(self.1.text))
            .border_1()
            .border_color(rgb(self.1.border))
            .rounded_md()
            .px_2()
            .py_1()
            .text_size(px(META))
            .child(self.0.clone())
    }
}

impl Explorer {
    fn control(
        &self,
        id: impl Into<ElementId>,
        action: Action,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let c = self.style;
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .h(px(30.))
            .rounded_md()
            .when(!enabled, |b| b.text_color(rgb(c.muted)))
            .when(enabled, |b| {
                b.cursor_pointer()
                    .hover(move |b| b.bg(rgb(c.hover)))
                    .active(move |b| b.bg(rgb(c.selected)))
                    .on_click(cx.listener(move |app, _, _, cx| app.dispatch(action.clone(), cx)))
            })
    }

    fn tool(
        &self,
        label: &'static str,
        shape: &'static [u8],
        action: Action,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let c = self.style;
        self.control(label, action, enabled, cx)
            .w(px(30.))
            .flex_shrink_0()
            .child(glyph(shape, 17.).text_color(rgb(if enabled { c.text } else { c.muted })))
            .tooltip(move |_, cx| cx.new(|_| Hint(label.into(), c)).into())
    }

    fn button(
        &self,
        id: impl Into<ElementId>,
        label: String,
        action: Action,
        active: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.control(id, action, true, cx)
            .px_2()
            .when(active, |b| b.bg(rgb(self.style.selected)))
            .child(div().truncate().child(label))
    }

    fn tabs(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        let mut strip = div()
            .id("tabs")
            .flex()
            .flex_1()
            .min_w_0()
            .overflow_x_scroll()
            .gap_1();
        for (index, page) in self.pages.iter().enumerate() {
            let name = page
                .tab
                .path
                .file_name()
                .unwrap_or(page.tab.path.as_os_str())
                .to_string_lossy();
            let active = index == self.active;
            strip = strip.child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .w(px(if self.layout.narrow { 128. } else { 204. }))
                    .rounded_lg()
                    .when(active, |tab| {
                        tab.bg(rgb(c.selected))
                            .border_1()
                            .border_color(rgb(c.border))
                    })
                    .child(
                        self.control(("tab", index), Action::Switch(index), true, cx)
                            .justify_start()
                            .pl_2()
                            .flex_1()
                            .min_w_0()
                            .child(glyph(icon!("folder"), 16.).text_color(rgb(c.accent)))
                            .child(div().truncate().child(name.into_owned())),
                    )
                    .when(self.pages.len() > 1, |tab| {
                        tab.child(
                            self.control(("close", index), Action::Close(index), true, cx)
                                .w(px(26.))
                                .child(glyph(icon!("x"), 14.).text_color(rgb(c.secondary))),
                        )
                    }),
            );
        }
        bar(40.)
            .child(self.tool(
                "Barra lateral",
                icon!("panel-left"),
                Action::ToggleSidebar,
                self.layout.sidebar > 48. || self.prefs.collapsed,
                cx,
            ))
            .child(
                strip.child(
                    self.tool("Nova aba · Ctrl+T", icon!("plus"), Action::New, true, cx)
                        .bg(rgb(c.surface))
                        .rounded_full(),
                ),
            )
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        let tab = &self.pages[self.active].tab;
        let mut row = bar(48.);
        for (label, shape, action, enabled) in [
            (
                "Voltar · Alt+←",
                icon!("arrow-left"),
                Action::Back,
                tab.can_back(),
            ),
            (
                "Avançar · Alt+→",
                icon!("arrow-right"),
                Action::Forward,
                tab.can_forward(),
            ),
            (
                "Subir · Alt+↑",
                icon!("arrow-up"),
                Action::Up,
                tab.path.parent().is_some(),
            ),
            ("Atualizar · F5", icon!("refresh-cw"), Action::Refresh, true),
        ] {
            row = row.child(self.tool(label, shape, action, enabled, cx));
        }
        let searching = self.editing == Some(Field::Filter);
        if self.layout.search || !searching {
            row = row.child(self.breadcrumbs(cx));
        }
        if self.layout.search || searching {
            let label = if searching {
                format!("{}▏", self.filter)
            } else if self.filter.is_empty() {
                "Filtrar nesta pasta".into()
            } else {
                self.filter.clone()
            };
            row = row.child(
                self.control("search", Action::Edit(Field::Filter), true, cx)
                    .when(self.layout.search, |b| b.w(px(224.)))
                    .when(!self.layout.search, |b| b.flex_1())
                    .min_w_0()
                    .justify_start()
                    .px_2()
                    .bg(rgb(c.surface))
                    .text_color(rgb(c.secondary))
                    .border_1()
                    .border_color(rgb(if searching { c.accent } else { c.border }))
                    .child(glyph(icon!("search"), 16.).text_color(rgb(c.secondary)))
                    .child(div().truncate().child(label)),
            );
        } else {
            row = row.child(self.tool(
                "Filtrar · Ctrl+F",
                icon!("search"),
                Action::Edit(Field::Filter),
                true,
                cx,
            ));
        }
        if !self.filter.is_empty() {
            row = row.child(self.tool("Limpar filtro", icon!("x"), Action::ClearFilter, true, cx));
        }
        row
    }

    fn breadcrumbs(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        let mut address = bar(32.)
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .rounded_lg()
            .bg(rgb(c.surface))
            .border_1()
            .border_color(rgb(c.border));
        if self.editing == Some(Field::Address) {
            return address
                .border_color(rgb(c.accent))
                .child(div().truncate().child(format!("{}▏", self.address)));
        }
        let path = &self.pages[self.active].tab.path;
        let limit = if self.layout.narrow {
            1
        } else if self.layout.rail {
            2
        } else {
            4
        };
        let mut parts = path.ancestors().take(limit).collect::<Vec<_>>();
        parts.reverse();
        address = address.child(self.tool(
            "Início",
            icon!("house"),
            Action::Open(self.places[0].1.clone()),
            true,
            cx,
        ));
        for (i, part) in parts.into_iter().enumerate() {
            let label = part
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "/".into());
            address = address
                .child(glyph(icon!("chevron-right"), 13.).text_color(rgb(c.secondary)))
                .child(
                    self.control(("crumb", i), Action::Open(part.into()), true, cx)
                        .min_w_0()
                        .max_w(px(170.))
                        .px_1()
                        .text_color(rgb(if part == path { c.text } else { c.secondary }))
                        .child(div().truncate().child(label)),
                );
        }
        address.child(div().flex_1()).child(self.tool(
            "Editar caminho · Ctrl+L",
            icon!("pencil"),
            Action::Edit(Field::Address),
            true,
            cx,
        ))
    }

    fn actions(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        let mut actions = bar(44.).border_b_1().border_color(rgb(c.border));
        if self.busy {
            return actions.py_2().child("Operação em andamento…");
        }
        let prompt = match self.editing {
            Some(Field::Create) => "Nova pasta",
            Some(Field::Rename) => "Renomear",
            Some(Field::Trash) => "Enviar à lixeira?",
            _ => "",
        };
        if !prompt.is_empty() {
            let trash = self.editing == Some(Field::Trash);
            let draft = if trash {
                self.draft.clone()
            } else {
                format!("{}▏", self.draft)
            };
            return actions
                .child(prompt)
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .bg(rgb(c.selected))
                        .text_color(rgb(c.text))
                        .child(draft),
                )
                .child(self.button("confirm", "Confirmar".into(), Action::Confirm, true, cx))
                .child(self.button("cancel", "Cancelar".into(), Action::Cancel, false, cx));
        }
        let selected = self.pages[self.active].selected.is_some();
        actions = actions
            .child(
                self.tool(
                    "Nova pasta · Ctrl+Shift+N",
                    icon!("circle-plus"),
                    Action::Create,
                    true,
                    cx,
                )
                .when(!self.layout.narrow, |b| b.w(px(114.)).child("Nova pasta")),
            )
            .child(div().w(px(1.)).h(px(18.)).bg(rgb(c.border)));
        for (label, shape, action, enabled) in [
            (
                "Recortar · Ctrl+X",
                icon!("scissors"),
                Action::Cut,
                selected,
            ),
            ("Copiar · Ctrl+C", icon!("copy"), Action::Copy, selected),
            (
                "Colar · Ctrl+V",
                icon!("clipboard-paste"),
                Action::Paste,
                self.clipboard.is_some(),
            ),
            ("Renomear · F2", icon!("pencil"), Action::Rename, selected),
            (
                "Lixeira · Delete",
                icon!("trash-2"),
                Action::Trash,
                selected,
            ),
        ] {
            actions = actions.child(self.tool(label, shape, action, enabled, cx));
        }
        actions
            .child(
                div()
                    .id("more")
                    .cursor_pointer()
                    .rounded_md()
                    .size(px(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(move |b| b.bg(rgb(c.hover)))
                    .child(glyph(icon!("ellipsis"), 18.).text_color(rgb(c.text)))
                    .tooltip(move |_, cx| cx.new(|_| Hint("Mais ações".into(), c)).into())
                    .on_click(cx.listener(|app, event: &ClickEvent, _, cx| {
                        app.show_menu(event.position(), cx)
                    })),
            )
            .child(div().flex_1())
            .child(self.tool(
                "Filtrar por nome",
                icon!("list-filter"),
                Action::Edit(Field::Filter),
                true,
                cx,
            ))
            .child(self.tool(
                "Inverter ordem por nome",
                icon!("arrow-up-down"),
                Action::Reverse,
                true,
                cx,
            ))
            .child(self.tool(
                "Alternar densidade",
                icon!("rows-3"),
                Action::Density,
                true,
                cx,
            ))
            .child(
                self.tool(
                    "Detalhes · Alt+Enter",
                    icon!("panel-right"),
                    Action::Details,
                    true,
                    cx,
                )
                .when(self.prefs.details, |b| b.bg(rgb(c.selected))),
            )
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        let rail = self.layout.rail;
        let mut places = div().id("places").flex_1().min_h_0().overflow_y_scroll();
        for (index, (name, path)) in self.places.iter().enumerate() {
            if index == 1 && !rail {
                places = places.child(
                    div()
                        .px_2()
                        .pt_4()
                        .pb_2()
                        .text_size(px(META))
                        .text_color(rgb(c.secondary))
                        .child("Acesso rápido"),
                );
            }
            let shape = match name.as_str() {
                "Início" => icon!("house"),
                "Downloads" => icon!("download"),
                "Documentos" => icon!("file-text"),
                "Imagens" => icon!("image"),
                "Música" => icon!("music"),
                "Vídeos" => icon!("film"),
                "Área de trabalho" => icon!("monitor"),
                _ if path.parent().is_none() => icon!("hard-drive"),
                _ => icon!("folder"),
            };
            let active = path == &self.pages[self.active].tab.path;
            let hint = name.clone();
            places = places.child(
                self.control(("place", index), Action::Open(path.clone()), true, cx)
                    .h(px(32.))
                    .mb(px(2.))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .when(active, |item| {
                        item.bg(rgb(c.selected)).border_color(rgb(c.border))
                    })
                    .child(glyph(shape, 18.).text_color(rgb(c.accent)))
                    .when(!rail, |b| b.justify_start().px_2().child(name.clone()))
                    .when(rail, |b| {
                        b.tooltip(move |_, cx| cx.new(|_| Hint(hint.clone(), c)).into())
                    }),
            );
        }
        div()
            .flex()
            .flex_col()
            .w(px(self.layout.sidebar))
            .flex_shrink_0()
            .px(px(if rail { 4. } else { 8. }))
            .py_2()
            .child(places)
            .child(
                self.control("settings", Action::Settings, true, cx)
                    .child(glyph(icon!("settings"), 18.).text_color(rgb(c.secondary)))
                    .when(rail, |b| {
                        b.tooltip(move |_, cx| cx.new(|_| Hint("Configurações".into(), c)).into())
                    })
                    .when(!rail, |b| b.justify_start().px_2().child("Configurações")),
            )
    }

    fn preferences(&self, cx: &mut Context<Self>) -> Div {
        bar(40.)
            .bg(rgb(self.style.window))
            .child("Tema")
            .child(self.tool(
                "Sistema",
                icon!("monitor"),
                Action::Theme(Theme::System),
                true,
                cx,
            ))
            .child(self.tool("Claro", icon!("sun"), Action::Theme(Theme::Light), true, cx))
            .child(self.tool(
                "Escuro",
                icon!("moon"),
                Action::Theme(Theme::Dark),
                true,
                cx,
            ))
            .child(div().flex_1())
            .child(self.button(
                "density",
                format!("Linhas {} px", ROW_HEIGHTS[self.prefs.density]),
                Action::Density,
                false,
                cx,
            ))
            .child(self.tool(
                "Fechar configurações",
                icon!("x"),
                Action::Settings,
                true,
                cx,
            ))
    }

    fn cell(&self, value: String, width: f32) -> Div {
        div()
            .w(px(width))
            .flex_shrink_0()
            .truncate()
            .text_size(px(META))
            .text_color(rgb(self.style.secondary))
            .child(value)
    }
    fn row(&self, row: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let page = &self.pages[self.active];
        let item = &page.tab.listing.entries[self.visible[row]];
        let path = item.path.clone();
        let c = self.style;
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
            "Pasta"
        } else {
            path.extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("Arquivo")
        };
        let size = if item.is_dir {
            "—".into()
        } else {
            file_size(item.size)
        };
        div()
            .id(("file", row))
            .w_full()
            .gap_1()
            .flex()
            .items_center()
            .px_3()
            .h(px(ROW_HEIGHTS[self.prefs.density]))
            .rounded_sm()
            .when(page.selected.as_ref() == Some(&path), |row| {
                row.bg(rgb(c.selected))
            })
            .hover(move |row| row.bg(rgb(c.hover)))
            .child(item_icon(
                &path,
                item.is_dir,
                if self.prefs.density == 1 { 17. } else { 20. },
            ))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener({
                    let target = path.clone();
                    move |app, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        app.pages[app.active].selected = Some(target.clone());
                        app.show_menu(event.position, cx);
                    }
                }),
            )
            .child(div().flex_1().min_w_0().truncate().child(item.name.clone()))
            .when(self.layout.date, |row| {
                row.child(self.cell(modified(), DATE))
            })
            .when(self.layout.kind, |row| {
                row.child(self.cell(kind.into(), KIND))
            })
            .child(self.cell(size, SIZE).text_right())
            .on_click(cx.listener(move |app, event: &ClickEvent, _, cx| {
                app.editing = None;
                app.menu = None;
                app.pages[app.active].selected = Some(path.clone());
                if event.click_count() == 2 {
                    app.activate(path.clone(), cx);
                }
                cx.notify();
            }))
    }
}

impl Render for Explorer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.style = self
            .theme_override
            .unwrap_or(self.prefs.theme)
            .palette(window.appearance());
        let width: f32 = window.viewport_size().width.into();
        let docked = self.prefs.details && width >= 1000.;
        self.layout = Layout::new(width, self.prefs.collapsed);
        if docked {
            let list_width = width - self.layout.sidebar - 280.;
            self.layout.kind = list_width >= 840.;
            self.layout.date = list_width >= 580.;
        }
        let c = self.style;
        let page = &self.pages[self.active];
        let count = self.visible.len();
        let status = match &page.tab.listing.error {
            Some(error) => error.clone(),
            None if page.tab.listing.loading => format!("Carregando…   {count} itens"),
            None if count == 0 && self.filter.is_empty() => "Pasta vazia".into(),
            None if count == 0 => "Nenhum resultado".into(),
            None if count == 1 => "1 item".into(),
            _ => format!("{count} itens"),
        };
        let status = if page.selected.is_some()
            && page.tab.listing.error.is_none()
            && !page.tab.listing.loading
        {
            format!("{status}   ·   1 selecionado")
        } else {
            status
        };
        let header = bar(32.)
            .px_3()
            .text_size(px(META))
            .text_color(rgb(c.secondary))
            .border_b_1()
            .border_color(rgb(c.border))
            .child(
                self.control("name", Action::Reverse, true, cx)
                    .flex_1()
                    .justify_start()
                    .child(if page.reverse { "Nome ↓" } else { "Nome ↑" }),
            )
            .when(self.layout.date, |h| {
                h.child(self.cell("Data de modificação".into(), DATE))
            })
            .when(self.layout.kind, |h| {
                h.child(self.cell("Tipo".into(), KIND))
            })
            .child(self.cell("Tamanho".into(), SIZE).text_right());
        // GPUI solicita apenas o intervalo visível e mantém a rolagem na aba.
        let list = uniform_list(
            "files",
            count,
            cx.processor(|app, range: std::ops::Range<usize>, _, cx| {
                range.map(|row| app.row(row, cx)).collect::<Vec<_>>()
            }),
        )
        .track_scroll(&page.scroll)
        .flex_1();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(c.backdrop())
            .text_color(rgb(c.text))
            .font_family("Inter")
            .text_size(px(LABEL))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(self.tabs(cx))
            .child(self.toolbar(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.sidebar(cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .mr_2()
                            .mb_2()
                            .overflow_hidden()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(c.border))
                            .bg(c.panel())
                            .when(self.settings, |panel| panel.child(self.preferences(cx)))
                            .child(self.actions(cx))
                            .child(header)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_h_0()
                                    .on_mouse_down(
                                        MouseButton::Right,
                                        cx.listener(|app, event: &MouseDownEvent, _, cx| {
                                            app.pages[app.active].selected = None;
                                            app.show_menu(event.position, cx);
                                        }),
                                    )
                                    .child(list),
                            )
                            .child(
                                bar(28.)
                                    .border_t_1()
                                    .border_color(rgb(c.border))
                                    .text_size(px(11.))
                                    .text_color(rgb(c.secondary))
                                    .child(status)
                                    .child(
                                        div()
                                            .px_2()
                                            .flex_1()
                                            .truncate()
                                            .text_color(rgb(c.accent))
                                            .child(self.message.clone()),
                                    )
                                    .when(!self.layout.narrow, |bar| {
                                        bar.child(self.timing.clone())
                                    }),
                            ),
                    )
                    .when(docked, |body| {
                        body.child(self.details_panel(cx).mb_2().mr_2().rounded_lg())
                    }),
            )
            .when(self.prefs.details && !docked, |root| {
                root.child(
                    self.details_panel(cx)
                        .absolute()
                        .right_0()
                        .top(px(88.))
                        .bottom_0()
                        .occlude()
                        .shadow_lg(),
                )
            })
            .when_some(self.menu.as_ref(), |root, menu| {
                root.child(self.context_menu(menu, window.viewport_size().height, cx))
            })
    }
}
