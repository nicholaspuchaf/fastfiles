mod activity;
#[cfg(target_os = "linux")]
mod linux;
mod productivity;
use super::*;
use chrono::{DateTime, Local};
use gpui::{div, uniform_list};
use rustfiles::locale::tr;

pub(crate) mod design;
use design::*;
pub(crate) mod effects;
mod files;
pub(crate) mod gestures;
mod icons;
pub(crate) mod media;
pub(crate) mod optics;
pub(crate) mod panels;
mod panes;
mod shortcuts;

fn file_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    for unit in ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        value /= 1024.;
        if value < 1024. {
            let label = format!("{value:.1} {unit}");
            return if rustfiles::locale::english() {
                label
            } else {
                label.replace('.', ",")
            };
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
                    .child(self.tab_handle(index, name.into_owned(), cx))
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
                tr("Barra lateral"),
                icon!("panel-left"),
                Action::ToggleSidebar,
                self.layout.sidebar > 48. || self.prefs.collapsed,
                cx,
            ))
            .child(
                strip.child(
                    self.tool(
                        tr("Nova aba · Ctrl+T"),
                        icon!("plus"),
                        Action::New,
                        true,
                        cx,
                    )
                    .bg(rgb(c.surface))
                    .rounded_full(),
                ),
            )
            .when(self.pages.len() > 1, |bar| {
                bar.child(self.detach_target(cx))
            })
            .child(
                self.tool(
                    tr("Dois painéis · F3"),
                    icon!("panel-right"),
                    Action::Split,
                    true,
                    cx,
                )
                .when(self.workspace.other.is_some(), |b| b.bg(rgb(c.selected))),
            )
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        let tab = &self.pages[self.active].tab;
        let mut row = bar(48.);
        for (label, shape, action, enabled) in [
            (
                tr("Voltar · Alt+←"),
                icon!("arrow-left"),
                Action::Back,
                tab.can_back(),
            ),
            (
                tr("Avançar · Alt+→"),
                icon!("arrow-right"),
                Action::Forward,
                tab.can_forward(),
            ),
            (
                tr("Subir · Alt+↑"),
                icon!("arrow-up"),
                Action::Up,
                tab.path.parent().is_some(),
            ),
            (
                tr("Atualizar · F5"),
                icon!("refresh-cw"),
                Action::Refresh,
                true,
            ),
        ] {
            row = row.child(self.tool(label, shape, action, enabled, cx));
        }
        let searching = self.editing == Some(Field::Filter);
        if self.pages[self.active].recursive {
            row = row.child(
                self.tool(
                    tr("Sair da busca recursiva"),
                    icon!("folder-tree"),
                    Action::Product(crate::productivity::Command::Recursive),
                    true,
                    cx,
                )
                .bg(rgb(c.selected)),
            );
        }
        if self.layout.search || !searching {
            row = row.child(self.breadcrumbs(cx));
        }
        if self.layout.search || searching {
            let label = if searching {
                format!("{}▏", self.pages[self.active].filter)
            } else if self.pages[self.active].filter.is_empty() {
                tr("Filtrar nesta pasta").into()
            } else {
                self.pages[self.active].filter.clone()
            };
            row = row.child(
                self.control("search", Action::Edit(Field::Filter), true, cx)
                    .when(self.layout.search, |b| b.w(px(224.)))
                    .when(!self.layout.search, |b| b.flex_1())
                    .min_w_0()
                    .justify_start()
                    .px_2()
                    .bg(c.glass(self.prefs.flat()))
                    .text_color(rgb(c.secondary))
                    .border_1()
                    .border_color(rgb(if searching { c.accent } else { c.border }))
                    .child(glyph(icon!("search"), 16.).text_color(rgb(c.secondary)))
                    .child(div().truncate().child(label)),
            );
        } else {
            row = row.child(self.tool(
                tr("Filtrar · Ctrl+F"),
                icon!("search"),
                Action::Edit(Field::Filter),
                true,
                cx,
            ));
        }
        if !self.pages[self.active].filter.is_empty() {
            row = row.child(self.tool(
                tr("Limpar filtro"),
                icon!("x"),
                Action::ClearFilter,
                true,
                cx,
            ));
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
            .bg(c.glass(self.prefs.flat()))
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
            tr("Início"),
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
                    self.drop_target(
                        self.control(("crumb", i), Action::Open(part.into()), true, cx)
                            .min_w_0()
                            .max_w(px(170.))
                            .px_1()
                            .text_color(rgb(if part == path { c.text } else { c.secondary }))
                            .child(div().truncate().child(label)),
                        part.into(),
                        cx,
                    ),
                );
        }
        address.child(div().flex_1()).child(self.tool(
            tr("Editar caminho · Ctrl+L"),
            icon!("pencil"),
            Action::Edit(Field::Address),
            true,
            cx,
        ))
    }

    fn actions(&self, cx: &mut Context<Self>) -> Div {
        let c = self.style;
        #[cfg(target_os = "linux")]
        if let Some(picker) = &self.linux.picker {
            return self.picker_bar(picker, cx);
        }
        let mut actions = bar(44.).border_b_1().border_color(rgb(c.border));
        use crate::archive_jobs::Command as Archive;
        if let Some(prompt) = &self.archive_job.pending {
            return actions
                .child(tr("Senha"))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .rounded_md()
                        .bg(rgb(c.selected))
                        .px_2()
                        .child(format!(
                            "{}▏",
                            "•".repeat(prompt.password.chars().count().min(64))
                        )),
                )
                .child(self.button(
                    "enter-password",
                    tr("Confirmar").into(),
                    Action::Archive(Archive::Confirm),
                    true,
                    cx,
                ))
                .child(self.button(
                    "cancel-password",
                    tr("Cancelar").into(),
                    Action::Archive(Archive::Cancel),
                    false,
                    cx,
                ));
        }
        if let Some((label, n)) = self.archive_job.running {
            return actions
                .child(tr(label))
                .when(label == "Compactando…", |row| {
                    row.child(
                        div()
                            .flex_1()
                            .h(px(6.))
                            .rounded_full()
                            .bg(rgb(c.hover))
                            .child(
                                div()
                                    .rounded_full()
                                    .h_full()
                                    .w(relative(n as f32 / 100.))
                                    .bg(rgb(c.accent)),
                            ),
                    )
                    .child(format!("{n}%"))
                });
        }
        let page = &self.pages[self.active];
        if let Some((_, protected)) = &page.tab.listing.archive {
            let label = if page.selection.is_empty() {
                "Extrair tudo"
            } else {
                "Extrair seleção"
            };
            return actions
                .child(glyph(icon!("file-archive"), 18.).text_color(rgb(c.accent)))
                .when(!self.layout.narrow, |row| {
                    row.child(tr(if *protected {
                        "Protegido por senha"
                    } else {
                        "Somente leitura"
                    }))
                })
                .child(self.button(
                    "extract",
                    tr(label).into(),
                    Action::Archive(Archive::Extract),
                    true,
                    cx,
                ))
                .child(self.button(
                    "verify",
                    tr("Verificar integridade").into(),
                    Action::Archive(Archive::Verify),
                    false,
                    cx,
                ))
                .child(self.tool(
                    tr("Mostrar itens ocultos"),
                    icon!("eye"),
                    Action::Hidden,
                    true,
                    cx,
                ));
        }
        if self.busy {
            return actions.py_2().child(tr("Operação em andamento…"));
        }
        let prompt = match self.editing {
            Some(Field::NewFile) => tr("Novo arquivo"),
            Some(Field::Create) => tr("Nova pasta"),
            Some(Field::Rename) => tr("Renomear"),
            Some(Field::Trash) => tr("Enviar à lixeira?"),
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
                .child(self.button("confirm", tr("Confirmar").into(), Action::Confirm, true, cx))
                .child(self.button("cancel", tr("Cancelar").into(), Action::Cancel, false, cx));
        }
        let single = self.pages[self.active].selection.len() == 1;
        let selected = self.pages[self.active].selected.is_some();
        actions = actions
            .child(
                self.tool(
                    tr("Nova pasta · Ctrl+Shift+N"),
                    icon!("circle-plus"),
                    Action::Create,
                    true,
                    cx,
                )
                .when(!self.layout.narrow, |b| {
                    b.w(px(114.)).child(tr("Nova pasta"))
                }),
            )
            .child(div().w(px(1.)).h(px(18.)).bg(rgb(c.border)));
        for (label, shape, action, enabled) in [
            (
                tr("Recortar · Ctrl+X"),
                icon!("scissors"),
                Action::Cut,
                selected,
            ),
            (tr("Copiar · Ctrl+C"), icon!("copy"), Action::Copy, selected),
            (
                tr("Colar · Ctrl+V"),
                icon!("clipboard-paste"),
                Action::Paste,
                true,
            ),
            (
                tr("Renomear · F2"),
                icon!("pencil"),
                Action::Rename,
                selected,
            ),
            (
                tr("Lixeira · Delete"),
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
                    .tooltip(move |_, cx| cx.new(|_| Hint(tr("Mais ações").into(), c)).into())
                    .on_click(cx.listener(|app, event: &ClickEvent, _, cx| {
                        app.show_menu(event.position(), cx)
                    })),
            )
            .child(div().flex_1())
            .when(!self.layout.narrow, |row| {
                row.child(self.tool(
                    tr("Prévia · Espaço"),
                    icon!("eye"),
                    Action::Preview,
                    single,
                    cx,
                ))
            })
            .child(self.tool(
                tr("Inverter ordem"),
                icon!("arrow-up-down"),
                Action::Reverse,
                true,
                cx,
            ))
            .child(if self.pages[self.active].grid {
                self.tool(
                    tr("Lista · Ctrl+1"),
                    icon!("rows-3"),
                    Action::Grid(false),
                    true,
                    cx,
                )
            } else {
                self.tool(
                    tr("Grade · Ctrl+2"),
                    icon!("layout-grid"),
                    Action::Grid(true),
                    true,
                    cx,
                )
            })
            .child(
                self.tool(
                    tr("Detalhes · Alt+Enter"),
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
                        .child(tr("Acesso rápido")),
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
            let name = tr(name).to_owned();
            let hint = name.clone();
            places = places.child(
                self.drop_target(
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
                    path.clone(),
                    cx,
                ),
            );
        }
        #[cfg(target_os = "linux")]
        if !self.picking() {
            places = places.child(
                self.control(
                    "devices",
                    Action::Linux(crate::linux::Cmd::Devices),
                    true,
                    cx,
                )
                .child(glyph(icon!("hard-drive"), 18.).text_color(rgb(c.accent)))
                .when(!rail, |b| {
                    b.justify_start().px_2().child(tr("Dispositivos e rede"))
                }),
            );
        }
        let sidebar = div()
            .flex()
            .flex_col()
            .w(px(self.layout.sidebar))
            .flex_shrink_0()
            .px(px(if rail { 4. } else { 8. }))
            .py_2()
            .child(
                places
                    .child(self.favorites(cx))
                    .child(self.volume_shortcuts(cx)),
            );
        if self.picking() {
            return sidebar;
        }
        sidebar
            .child(
                self.control(
                    "trash-view",
                    Action::Jobs(crate::transfers::Command::Trash),
                    true,
                    cx,
                )
                .child(glyph(icon!("trash-2"), 18.).text_color(rgb(c.secondary)))
                .when(!rail, |b| b.justify_start().px_2().child(tr("Lixeira"))),
            )
            .child(
                self.control(
                    "job-view",
                    Action::Jobs(crate::transfers::Command::History),
                    true,
                    cx,
                )
                .child(glyph(icon!("history"), 18.).text_color(rgb(c.secondary)))
                .when(!rail, |b| b.justify_start().px_2().child(tr("Operações"))),
            )
            .child(
                self.control(
                    "palette",
                    Action::Product(crate::productivity::Command::Palette),
                    true,
                    cx,
                )
                .child(glyph(icon!("command"), 18.).text_color(rgb(c.secondary)))
                .when(!rail, |b| b.justify_start().px_2().child(tr("Comandos"))),
            )
            .child(
                self.control("settings", Action::Settings, true, cx)
                    .child(glyph(icon!("settings"), 18.).text_color(rgb(c.secondary)))
                    .when(rail, |b| {
                        b.tooltip(move |_, cx| {
                            cx.new(|_| Hint(tr("Configurações").into(), c)).into()
                        })
                    })
                    .when(!rail, |b| {
                        b.justify_start().px_2().child(tr("Configurações"))
                    }),
            )
    }

    fn preferences(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        use rustfiles::locale::Language;
        let mut row = bar(40.).when(!self.layout.narrow, |r| r.child(tr("Idioma")));
        for (i, (value, label)) in [
            (Language::System, tr("Sistema")),
            (Language::Portuguese, "Português"),
            (Language::English, "English"),
        ]
        .into_iter()
        .enumerate()
        {
            row = row.child(
                self.button(
                    ("language", i),
                    label.into(),
                    Action::Language(value),
                    self.prefs.language == value,
                    cx,
                )
                .when(self.prefs.language == value, |b| {
                    b.text_color(rgb(self.style.accent))
                }),
            );
        }
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .bg(rgb(self.style.window))
            .id("preferences")
            .max_h(px(242.))
            .overflow_x_scroll()
            .overflow_y_scroll()
            .child(self.appearance_settings(cx))
            .child(self.material_settings(cx))
            .child(row)
            .map(|view| {
                #[cfg(target_os = "linux")]
                let view = view.child(self.linux_settings(cx));
                view
            })
    }
    fn appearance_settings(&self, cx: &mut Context<Self>) -> Div {
        bar(40.)
            .bg(rgb(self.style.window))
            .when(!self.layout.narrow, |row| row.child(tr("Tema")))
            .child(self.tool(
                tr("Sistema"),
                icon!("monitor"),
                Action::Theme(Theme::System),
                true,
                cx,
            ))
            .child(self.tool(
                tr("Claro"),
                icon!("sun"),
                Action::Theme(Theme::Light),
                true,
                cx,
            ))
            .child(self.tool(
                tr("Escuro"),
                icon!("moon"),
                Action::Theme(Theme::Dark),
                true,
                cx,
            ))
            .child(div().flex_1())
            .child(
                self.tool(
                    "Liquid Glass",
                    icon!("layers"),
                    Action::Glass,
                    self.prefs.quality != Quality::Fast,
                    cx,
                )
                .when(!self.prefs.flat(), |b| b.bg(rgb(self.style.selected))),
            )
            .child(
                self.tool(
                    tr("Animações"),
                    icon!("sparkles"),
                    Action::Motion,
                    self.prefs.quality != Quality::Fast,
                    cx,
                )
                .when(!self.prefs.still(), |b| b.bg(rgb(self.style.selected))),
            )
            .child(self.button(
                "density",
                rustfiles::localized!(
                    "Linhas {} px",
                    "Rows {} px",
                    ROW_HEIGHTS[self.prefs.density]
                ),
                Action::Density,
                false,
                cx,
            ))
            .child(self.tool(
                tr("Fechar configurações"),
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
}

impl Render for Explorer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme_override.unwrap_or(self.prefs.theme);
        self.style = match theme {
            Theme::Custom => self.custom_theme.unwrap_or_default(),
            _ => theme.palette(window.appearance()),
        };
        self.style.active = window.is_window_active();
        if let Some(accent) = self.prefs.accent.filter(|&v| v <= 0xffffff) {
            self.style.accent = accent;
        }
        self.update_effects(window, cx);
        if self.applied_opaque != self.prefs.flat() {
            self.applied_opaque = self.prefs.flat();
            window.set_background_appearance(if self.applied_opaque {
                WindowBackgroundAppearance::Opaque
            } else {
                WindowBackgroundAppearance::Blurred
            });
        }
        self.sync_folder_size();
        self.media.begin_frame();
        let width: f32 = window.viewport_size().width.into();
        let split = self.workspace.other.is_some();
        let docked = self.prefs.details && width >= 1000. && !split;
        let old_columns = self.columns();
        self.layout = Layout::new(width, &self.prefs, docked);
        let (active_width, secondary_width) = self.pane_widths(width);
        self.workspace.hide_sizes =
            split && active_width.min(secondary_width) < 140. + self.prefs.widths.size;
        if split {
            self.layout.date = false;
            self.layout.kind = false;
            self.layout.grid_columns =
                (((active_width - 18.) / (self.layout.tile_height + 6.)) as usize).max(1);
        }
        if old_columns != self.columns() {
            self.scroll_to_selection();
        }
        if self.pages[self.active].selected.is_none() {
            self.preview = false;
        }
        if !self.preview {
            self.close_media(cx)
        }
        let columns = self.columns();
        let c = self.style;
        let page = &self.pages[self.active];
        let count = self.visible.len();
        let status = match &page.tab.listing.error {
            Some(error) => error.clone(),
            None if page.tab.listing.loading => {
                rustfiles::localized!("Carregando…   {count} itens", "Loading…   {count} items")
            }
            None if count == 0 && self.pages[self.active].filter.is_empty() => {
                tr("Pasta vazia").into()
            }
            None if count == 0 => tr("Nenhum resultado").into(),
            None if count == 1 => "1 item".into(),
            _ => rustfiles::localized!("{count} itens", "{count} items"),
        };
        let status = if page.selected.is_some()
            && page.tab.listing.error.is_none()
            && !page.tab.listing.loading
        {
            match page.selection.len() {
                1 => rustfiles::localized!(
                    "{status}   ·   1 selecionado",
                    "{status}   ·   1 selected"
                ),
                n => rustfiles::localized!(
                    "{status}   ·   {n} selecionados",
                    "{status}   ·   {n} selected"
                ),
            }
        } else {
            status
        };
        let status = if page.selection_bytes > 0 {
            format!("{status}   ·   {}", file_size(page.selection_bytes))
        } else {
            status
        };
        let header = self.header(cx);
        let list = self.pane_list(self.active, columns, cx);
        let secondary = self
            .workspace
            .other
            .map(|pane| self.secondary_pane(pane, secondary_width, cx));
        let (before, after) = if self.workspace.active_right {
            (secondary, None)
        } else {
            (None, secondary)
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(c.backdrop(self.prefs.flat()))
            .overflow_hidden()
            .when(!self.prefs.flat(), |root| {
                root.child(
                    svg()
                        .data(include_bytes!("../assets/reflection.svg"))
                        .absolute()
                        .top(self.effects.glint.y)
                        .left(self.effects.glint.x)
                        .w(px(540.))
                        .h(px(340.))
                        .text_color(rgb(c.accent).alpha(if self.high_glass() {
                            0.30
                        } else {
                            0.14
                        })),
                )
            })
            .text_color(rgb(c.text))
            .font_family(if cfg!(windows) { "Segoe UI" } else { "Inter" })
            .text_size(px(LABEL))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_mouse_move(cx.listener(Self::pointer_moved))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|app, _, window, cx| app.end_gesture(window, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|app, _, window, cx| app.end_gesture(window, cx)),
            )
            .when(!self.picking(), |view| view.child(self.tabs(cx)))
            .child(self.toolbar(cx))
            .when(split, |root| root.child(self.actions(cx)))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.sidebar(cx))
                    .when_some(before, |body, pane| {
                        body.child(pane).child(self.divider(cx))
                    })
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
                            .bg(c.panel(self.prefs.flat()))
                            .when(self.high_glass(), |panel| {
                                panel.when_some(self.effects.glass.clone(), |panel, glass| {
                                    panel.child(
                                        img(glass)
                                            .absolute()
                                            .top_0()
                                            .left_0()
                                            .size_full()
                                            .object_fit(ObjectFit::Fill),
                                    )
                                })
                            })
                            .when(self.settings, |panel| panel.child(self.preferences(cx)))
                            .when(!split, |panel| panel.child(self.actions(cx)))
                            .when(split, |panel| {
                                panel
                                    .border_color(rgb(c.accent).alpha(0.6))
                                    .child(self.pane_title(self.active, cx))
                            })
                            .when(!page.grid, |p| p.child(header))
                            .child(div().flex().flex_col().flex_1().min_h_0().child(list))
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
                                    .when(
                                        !self.layout.narrow && (!split || active_width > 420.),
                                        |bar| bar.child(self.timing.clone()),
                                    ),
                            ),
                    )
                    .when_some(after, |body, pane| body.child(self.divider(cx)).child(pane))
                    .when(docked, |body| {
                        body.child(appear(
                            self.details_panel(cx).mb_2().mr_2().rounded_lg(),
                            "details-open",
                            180,
                            self.prefs.still(),
                        ))
                    }),
            )
            .children(self.selection_box())
            .when(self.prefs.details && !docked, |root| {
                root.child(appear(
                    self.details_panel(cx)
                        .absolute()
                        .right_0()
                        .top(px(88.))
                        .bottom_0()
                        .occlude()
                        .shadow_lg(),
                    "overlay-details",
                    180,
                    self.prefs.still(),
                ))
            })
            .children(self.activity(cx))
            .children(self.product_panel(cx))
            .map(|view| {
                #[cfg(target_os = "linux")]
                let view = view.when(self.linux.panel, |v| v.child(self.devices_panel(cx)));
                view
            })
            .when(self.preview, |root| root.child(self.preview_overlay(cx)))
            .when_some(self.menu.as_ref(), |root, menu| {
                root.child(self.context_menu(menu, window.viewport_size().height, cx))
            })
    }
}
