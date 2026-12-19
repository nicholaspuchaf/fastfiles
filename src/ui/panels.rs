use super::*;
use rustfiles::locale::tr;

#[derive(Clone)]
pub(crate) enum Submenu {
    Back,
    Compress,
    Folder(PathBuf),
}

pub(crate) struct Menu {
    parent: Option<Box<Menu>>,
    radial: bool,
    pub position: Point<Pixels>,
    pub current: usize,
    quick: usize,
    scroll: ScrollHandle,
    items: Vec<(&'static str, &'static [u8], Action)>,
}

impl Explorer {
    pub(crate) fn show_menu(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if self.picking() {
            return;
        }
        self.editing = None;
        let page = &self.pages[self.active];
        let mut items = Vec::new();
        let mut quick = 0;
        use crate::archive_jobs::Command as Archive;
        if page.tab.listing.archive.is_some() {
            if let Some(path) = &page.selected {
                if page.selection.len() == 1
                    && page
                        .tab
                        .listing
                        .entries
                        .iter()
                        .any(|e| e.is_dir && &e.path == path)
                {
                    items.push((tr("Abrir"), icon!("folder"), Action::Activate(path.clone())));
                }
            }
            items.push((
                tr(if page.selection.is_empty() {
                    "Extrair tudo"
                } else {
                    "Extrair seleção"
                }),
                icon!("file-archive"),
                Action::Archive(Archive::Extract),
            ));
            items.push((
                tr("Verificar integridade"),
                icon!("check"),
                Action::Archive(Archive::Verify),
            ));
        } else if let Some(path) = &page.selected {
            if !self.busy {
                items.extend([
                    (tr("Recortar"), icon!("scissors"), Action::Cut),
                    (tr("Copiar"), icon!("copy"), Action::Copy),
                    (tr("Renomear"), icon!("pencil"), Action::Rename),
                    (tr("Excluir"), icon!("trash-2"), Action::Trash),
                ]);
                quick = items.len();
            }
            if page.selection.len() == 1 {
                items.push((
                    tr("Abrir"),
                    icon!("external-link"),
                    Action::Activate(path.clone()),
                ));
                let is_file = page
                    .tab
                    .listing
                    .entries
                    .iter()
                    .any(|e| !e.is_dir && e.path == *path);
                if is_file && rustfiles::archives::supported(path) && !self.busy {
                    items.push((
                        tr("Extrair aqui"),
                        icon!("archive-restore"),
                        Action::Archive(Archive::ExtractHere),
                    ));
                }
                #[cfg(target_os = "linux")]
                if is_file {
                    items.push((
                        tr("Abrir com…"),
                        icon!("external-link"),
                        Action::Linux(crate::linux::Cmd::OpenWith(path.clone())),
                    ));
                }
                items.push((tr("Prévia"), icon!("eye"), Action::Preview));
            }
            if !self.busy {
                items.push((tr("Duplicar"), icon!("layers"), Action::Duplicate));
                items.push((
                    tr("Compactar em…"),
                    icon!("file-archive"),
                    Action::Submenu(Submenu::Compress),
                ));
            }
        } else {
            items.push((tr("Atualizar"), icon!("refresh-cw"), Action::Refresh));
            if !self.busy {
                items.push((tr("Nova pasta"), icon!("circle-plus"), Action::Create));
                items.push((tr("Novo arquivo"), icon!("file"), Action::NewFile));
                items.push((tr("Colar"), icon!("clipboard-paste"), Action::Paste));
            }
        }
        if page.selection.len() <= 1 {
            let folder = page.selected.as_ref().map_or(Some(&page.tab.path), |path| {
                page.tab
                    .listing
                    .entries
                    .iter()
                    .find(|entry| entry.is_dir && entry.path == *path)
                    .map(|entry| &entry.path)
            });
            if let Some(folder) = folder {
                if page.tab.listing.archive.is_none() && folder.to_str().is_some() {
                    items.push((
                        tr("Ícone da pasta"),
                        icon!("folder-open"),
                        Action::Submenu(Submenu::Folder(folder.clone())),
                    ));
                }
                let label = if self.prefs.favorites.contains(folder) {
                    tr("Desafixar dos favoritos")
                } else {
                    tr("Fixar nos favoritos")
                };
                items.push((label, icon!("folder"), Action::Favorite(folder.clone())));
            }
        }
        if page.selection.is_empty() && page.tab.listing.archive.is_none() {
            items.push((tr("Abrir no terminal"), icon!("monitor"), Action::Terminal));
            let label = if page.hidden {
                tr("Ocultar itens ocultos")
            } else {
                tr("Mostrar itens ocultos")
            };
            items.push((label, icon!("eye"), Action::Hidden));
        }
        let label = if page.selection.len() > 1 {
            tr("Copiar caminhos")
        } else {
            tr("Copiar caminho")
        };
        items.push((label, icon!("link"), Action::CopyPath));
        items.push((tr("Propriedades"), icon!("info"), Action::Properties));
        items.push((
            tr("Mais opções"),
            icon!("ellipsis"),
            Action::Product(crate::productivity::Command::Palette),
        ));
        self.menu = Some(Menu {
            parent: None,
            radial: false,
            quick,
            scroll: ScrollHandle::new(),
            position,
            current: quick,
            items,
        });
        cx.notify();
    }

    pub(crate) fn menu_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(menu) = &mut self.menu else { return };
        let length = menu.items.len();
        match key {
            "left" | "escape" if menu.parent.is_some() => return self.submenu(Submenu::Back, cx),
            "right" if !menu.radial && matches!(menu.items[menu.current].2, Action::Submenu(_)) => {
                let action = menu.items[menu.current].2.clone();
                return self.dispatch(action, cx);
            }
            "right" if menu.radial => menu.current = (menu.current + 1) % length,
            "left" if menu.radial => menu.current = (menu.current + length - 1) % length,
            "right" if menu.current < menu.quick => menu.current = (menu.current + 1) % menu.quick,
            "left" if menu.current < menu.quick => {
                menu.current = (menu.current + menu.quick - 1) % menu.quick
            }
            "down" if menu.current < menu.quick => menu.current = menu.quick,
            "down" => menu.current = (menu.current + 1) % length,
            "up" if menu.current < menu.quick => menu.current = length - 1,
            "up" if menu.current == menu.quick => {
                menu.current = if menu.quick == 0 { length - 1 } else { 0 }
            }
            "up" => menu.current -= 1,
            "enter" => {
                let action = menu.items[menu.current].2.clone();
                self.dispatch(action, cx);
            }
            "escape" => self.menu = None,
            _ => return,
        }
        if let Some(menu) = &self.menu {
            menu.scroll.scroll_to_item(if menu.quick == 0 {
                menu.current
            } else if menu.current < menu.quick {
                0
            } else {
                menu.current - menu.quick + 1
            });
        }
        cx.notify();
    }

    pub(super) fn context_menu(
        &self,
        menu: &Menu,
        height: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if menu.radial {
            return self.radial_menu(menu, cx);
        }
        let c = self.style;
        let mut panel = div()
            .id("context-menu")
            .occlude()
            .w(px(268.))
            .track_scroll(&menu.scroll)
            .max_h(height - px(16.))
            .overflow_y_scroll()
            .bg(if self.prefs.flat() {
                rgb(c.surface).into()
            } else {
                linear_gradient(
                    155.,
                    linear_color_stop(rgb(c.hover).alpha(0.99), 0.),
                    linear_color_stop(rgb(c.surface).alpha(0.98), 0.78),
                )
            })
            .border_1()
            .border_color(rgb(c.border))
            .rounded_lg()
            .when(self.prefs.quality != Quality::Fast, |d| d.shadow_lg())
            .p_1()
            .on_mouse_down_out(cx.listener(|app, _, _, cx| {
                app.menu = None;
                cx.notify();
            }));
        if menu.quick > 0 {
            let mut strip = div()
                .flex()
                .gap_1()
                .pb_1()
                .mb_1()
                .border_b_1()
                .border_color(rgb(c.border));
            for (i, (name, icon, action)) in menu.items.iter().take(menu.quick).enumerate() {
                let hint = format!("{}  {}", name, shortcut(action));
                strip = strip.child(
                    self.control(("quick-action", i), action.clone(), true, cx)
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .h(px(54.))
                        .gap_1()
                        .text_size(px(11.))
                        .when(i == menu.current, |b| b.bg(rgb(c.selected)))
                        .child(glyph(icon, 17.).text_color(rgb(c.text)))
                        .child(*name)
                        .tooltip(move |_, cx| cx.new(|_| Hint(hint.clone(), c)).into()),
                );
            }
            panel = panel.child(strip);
        }
        for (i, (name, icon, action)) in menu.items.iter().enumerate().skip(menu.quick) {
            let separate = matches!(
                action,
                Action::CopyPath | Action::Product(_) | Action::Terminal
            );
            panel = panel.child(
                div()
                    .when(separate, |d| {
                        d.mt_1().pt_1().border_t_1().border_color(rgb(c.border))
                    })
                    .child(
                        self.control(("command", i), action.clone(), true, cx)
                            .justify_start()
                            .h(px(31.))
                            .px_2()
                            .when(i == menu.current, |b| b.bg(rgb(c.selected)))
                            .child(glyph(icon, 16.).text_color(rgb(c.secondary)))
                            .child(div().flex_1().truncate().child(*name))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(c.secondary))
                                    .child(shortcut(action)),
                            ),
                    ),
            );
        }
        deferred(
            anchored()
                .position(menu.position)
                .snap_to_window_with_margin(px(6.))
                .child(appear(
                    div().child(panel),
                    "menu-open",
                    80,
                    self.prefs.still(),
                )),
        )
        .with_priority(1)
        .into_any_element()
    }

    pub(super) fn preview_overlay(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let c = self.style;
        let panel = div()
            .relative()
            .w(relative(0.86))
            .h(relative(0.84))
            .max_w(px(1060.))
            .max_h(px(820.))
            .rounded_xl()
            .overflow_hidden()
            .border_1()
            .border_color(rgb(c.border))
            .shadow_lg()
            .occlude()
            .child(self.preview_panel(cx))
            .child(
                self.tool(
                    tr("Fechar prévia · Esc"),
                    icon!("x"),
                    Action::Preview,
                    true,
                    cx,
                )
                .absolute()
                .right_2()
                .top_2()
                .bg(rgb(c.surface)),
            );
        let overlay = div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x00000099))
            .child(panel);
        appear(overlay, "preview-open", 200, self.prefs.still())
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
                    .child(self.item_icon(path, folder, 76.)),
            )
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_center()
                    .pb_4()
                    .child(title),
            );
        let mut values = vec![(
            tr("Tipo"),
            if folder {
                tr("Pasta").into()
            } else {
                path.extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_uppercase()
            },
        )];
        if let Some(item) = item {
            if !folder {
                values.push((tr("Tamanho"), file_size(item.size)));
            }
            if let Some(date) = item.modified {
                values.push((
                    tr("Modificado"),
                    DateTime::<Local>::from(date)
                        .format("%d/%m/%Y %H:%M")
                        .to_string(),
                ));
            }
        } else {
            values.push((tr("Itens"), page.tab.listing.entries.len().to_string()));
        }
        if folder {
            let job = self.folder_size.as_ref().filter(|job| job.path == *path);
            let label = match job {
                Some(job) => match &job.result {
                    Some(size) => {
                        let mut text = file_size(size.bytes);
                        if size.errors > 0 {
                            text.push_str(tr(" (parcial)"));
                        }
                        values.push((tr("Tamanho"), text));
                        tr("Recalcular tamanho")
                    }
                    None => tr("Cancelar cálculo"),
                },
                None => tr("Calcular tamanho"),
            };
            let folder = path.clone();
            body =
                body.child(
                    div()
                        .id("folder-size")
                        .flex()
                        .justify_center()
                        .mb_3()
                        .py_1()
                        .rounded_md()
                        .cursor_pointer()
                        .bg(rgb(c.selected))
                        .hover(move |button| button.bg(rgb(c.hover)))
                        .on_click(cx.listener(move |app, _, _, cx| {
                            app.toggle_folder_size(folder.clone(), cx)
                        }))
                        .child(label),
                );
        }
        values.push((tr("Caminho"), path.display().to_string()));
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
            tr("Copiar caminho").into(),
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
                    .child(tr("Detalhes"))
                    .child(div().flex_1())
                    .child(self.tool(tr("Fechar detalhes"), icon!("x"), Action::Details, true, cx)),
            )
            .child(body)
    }
}

fn shortcut(action: &Action) -> &'static str {
    match action {
        Action::Submenu(Submenu::Back) => "Esc",
        Action::Submenu(_) => "›",
        Action::Cut => "Ctrl+X",
        Action::Copy => "Ctrl+C",
        Action::Rename => "F2",
        Action::Trash => "Delete",
        Action::Activate(_) => "Enter",
        Action::Preview => tr("Espaço"),
        Action::Duplicate => "Ctrl+D",
        Action::CopyPath => "Ctrl+Shift+C",
        Action::Properties => "Alt+Enter",
        Action::Terminal => "F4",
        Action::Refresh => "F5",
        Action::Create => "Ctrl+Shift+N",
        Action::NewFile => "Ctrl+N",
        Action::Paste => "Ctrl+V",
        Action::Hidden => "Ctrl+H",
        Action::Product(_) => "Ctrl+Shift+P",
        _ => "",
    }
}

impl Explorer {
    pub(crate) fn submenu(&mut self, kind: Submenu, cx: &mut Context<Self>) {
        use crate::archive_jobs::Command;
        use rustfiles::archives::Format;
        let Some(parent) = self.menu.take() else {
            return;
        };
        let mut items = vec![(
            tr("Voltar"),
            icon!("arrow-left"),
            Action::Submenu(Submenu::Back),
        )];
        match kind {
            Submenu::Back => {
                self.menu = parent.parent.map(|p| *p);
                cx.notify();
                return;
            }
            Submenu::Compress => {
                for format in Format::ALL {
                    items.push((
                        format.extension(),
                        icon!("file-archive"),
                        Action::Archive(Command::Create(format, false)),
                    ));
                }
                items.push((
                    tr("Criar ZIP com senha"),
                    icon!("file-archive"),
                    Action::Archive(Command::Create(Format::Zip, true)),
                ));
            }
            Submenu::Folder(path) => {
                for (i, &(name, mark, _)) in icons::FOLDERS.iter().enumerate() {
                    items.push((tr(name), mark, Action::FolderIcon(path.clone(), i)));
                }
            }
        }
        self.menu = Some(Menu {
            position: parent.position,
            parent: Some(Box::new(parent)),
            radial: false,
            quick: 0,
            current: 1,
            scroll: ScrollHandle::new(),
            items,
        });
        cx.notify();
    }

    pub(crate) fn show_radial(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.show_menu(position, cx);
        if let Some(menu) = &mut self.menu {
            menu.items.retain(|(_, _, action)| {
                !matches!(
                    action,
                    Action::Trash | Action::Favorite(_) | Action::Duplicate | Action::Product(_)
                )
            });
            menu.items.truncate(8);
            menu.current = 0;
            menu.quick = 0;
            menu.radial = true;
        }
    }

    fn radial_menu(&self, menu: &Menu, cx: &mut Context<Self>) -> AnyElement {
        let c = self.style;
        let mut ring = div()
            .occlude()
            .relative()
            .size(px(236.))
            .rounded_full()
            .bg(rgb(c.surface).alpha(if self.prefs.flat() { 1. } else { 0.98 }))
            .border_1()
            .border_color(rgb(c.border))
            .flex()
            .justify_center()
            .items_center()
            .child(
                div()
                    .w(px(110.))
                    .text_center()
                    .text_size(px(12.))
                    .child(menu.items[menu.current].0),
            )
            .on_mouse_down_out(cx.listener(|app, _, _, cx| {
                app.menu = None;
                cx.notify();
            }));
        for (i, (_, icon, action)) in menu.items.iter().enumerate() {
            let angle = i as f32 * std::f32::consts::TAU / menu.items.len() as f32;
            ring = ring.child(
                self.control(("radial", i), action.clone(), true, cx)
                    .absolute()
                    .size(px(42.))
                    .rounded_full()
                    .left(px(96. + 86. * angle.sin()))
                    .top(px(96. - 86. * angle.cos()))
                    .when(i == menu.current, |b| {
                        b.bg(rgb(c.selected)).text_color(rgb(c.accent))
                    })
                    .on_hover(cx.listener(move |app, inside: &bool, _, cx| {
                        if *inside {
                            if let Some(menu) =
                                app.menu.as_mut().filter(|m| m.radial && i < m.items.len())
                            {
                                menu.current = i;
                                cx.notify();
                            }
                        }
                    }))
                    .child(glyph(icon, 21.).text_color(rgb(if i == menu.current {
                        c.accent
                    } else {
                        c.text
                    }))),
            );
        }
        deferred(
            anchored()
                .position(menu.position - point(px(118.), px(118.)))
                .snap_to_window_with_margin(px(6.))
                .child(appear(
                    div().child(ring),
                    "radial-open",
                    100,
                    self.prefs.still(),
                )),
        )
        .with_priority(1)
        .into_any_element()
    }
}

#[cfg(all(test, feature = "screenshot"))]
mod tests {
    use super::{Action, Explorer, Submenu};
    use gpui::{point, px, size, Modifiers, MouseButton};

    #[gpui::test]
    fn radial_folder_icon_and_compression_submenus(cx: &mut gpui::TestAppContext) {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("docs");
        std::fs::create_dir(&folder).unwrap();
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(root.path().to_owned()));
            app.prefs = crate::preferences::Preferences {
                reduce_motion: true,
                ..Default::default()
            };
            app.save = std::sync::mpsc::channel().0;
            app.pages[0].grid = true;
            let listing = &mut app.pages[0].tab.listing;
            let start = std::time::Instant::now();
            while listing.loading {
                assert!(start.elapsed().as_secs() < 5);
                listing.poll();
                std::thread::yield_now();
            }
            app.filter_rows();
            app
        });
        cx.simulate_resize(size(px(1060.), px(680.)));
        cx.run_until_parked();
        let pos = point(px(310.), px(188.));
        cx.simulate_mouse_down(pos, MouseButton::Middle, Modifiers::default());
        cx.simulate_mouse_up(pos, MouseButton::Middle, Modifiers::default());
        assert!(view.read_with(cx, |app, _| app.menu.as_ref().is_some_and(|m| m.radial)));
        cx.simulate_keystrokes("escape shift-f10");
        for kind in [Submenu::Compress, Submenu::Folder(folder.clone())] {
            view.update(cx, |app, _| {
                let menu = app.menu.as_mut().unwrap();
                menu.current = menu
                    .items
                    .iter()
                    .position(|(_, _, a)| {
                        matches!(
                            (&kind, a),
                            (Submenu::Compress, Action::Submenu(Submenu::Compress))
                                | (Submenu::Folder(_), Action::Submenu(Submenu::Folder(_)))
                        )
                    })
                    .unwrap();
            });
            cx.simulate_keystrokes("right");
            assert!(view.read_with(cx, |app, _| app.menu.as_ref().unwrap().parent.is_some()));
            if matches!(kind, Submenu::Compress) {
                assert_eq!(
                    view.read_with(cx, |app, _| app.menu.as_ref().unwrap().items.len()),
                    rustfiles::archives::Format::ALL.len() + 2
                );
                cx.simulate_keystrokes("left");
            } else {
                cx.simulate_keystrokes("down enter");
            }
        }
        assert_eq!(
            view.read_with(cx, |app, _| app.prefs.folder_icons[&folder]),
            1
        );
    }
}
