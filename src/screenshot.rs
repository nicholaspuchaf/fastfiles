use super::*;
use std::{sync::Arc, time::Instant};

pub fn capture() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(2);
    let resolution = args.next().unwrap_or_else(|| "1280x720".into());
    let (width, height) = resolution
        .split_once('x')
        .ok_or("Use LARGURAxALTURA, por exemplo 1280x720")?;
    let width: u32 = width.parse()?;
    let height: u32 = height.parse()?;
    if !(320..=4096).contains(&width) || !(240..=4096).contains(&height) {
        return Err("Resolução fora dos limites de 320x240 a 4096x4096".into());
    }
    let folder = std::path::absolute(args.next().unwrap_or_else(|| ".".into()))?;
    let mut settings = false;
    let mut details = false;
    let mut menu = false;
    let mut radial = false;
    let mut compress = false;
    let mut quality = ui::design::Quality::Balanced;
    let mut selection = Vec::new();
    let mut grid = false;
    let mut preview = false;
    let mut opaque = false;
    let mut split = None;
    #[cfg(target_os = "linux")]
    let mut devices = false;
    #[cfg(target_os = "linux")]
    let mut save = false;
    let mut transfers = false;
    let mut palette = false;
    while let Some(option) = args.next() {
        match option.as_str() {
            #[cfg(target_os = "linux")]
            "--devices" => devices = true,
            #[cfg(target_os = "linux")]
            "--save" => save = true,
            "--transfers" => transfers = true,
            "--palette" => palette = true,
            "--settings" => settings = true,
            "--details" => details = true,
            "--menu" => menu = true,
            "--radial" => radial = true,
            "--compress" => compress = true,
            "--glass" => quality = ui::design::Quality::High,
            "--performance" => quality = ui::design::Quality::Fast,
            "--grid" => grid = true,
            "--preview" => preview = true,
            "--opaque" => opaque = true,
            "--split" => {
                let path = args.next().ok_or("Informe a segunda pasta após --split")?;
                split = Some(std::path::absolute(path)?);
            }
            "--select" => selection.push(args.next().ok_or("Informe o nome após --select")?),
            _ => return Err(format!("Opção desconhecida: {option}").into()),
        }
    }
    let output = PathBuf::from(format!(".preview/rustfiles-{width}x{height}.png"));
    let fonts = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("sans-serif"));
    let mut app = HeadlessAppContext::with_platform(
        fonts,
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    let window = app.open_window(size(px(width as f32), px(height as f32)), |window, cx| {
        cx.new(|cx| {
            let mut app = Explorer::new(window, cx, Some(folder));
            if let Some(path) = split {
                app.pages.push(Page::new(path, grid));
                app.dispatch(Action::Split, cx);
            }
            app
        })
    })?;
    // A fila de arquivos usa tempo real, mas o GPUI de testes usa um relógio simulado.
    app.simulate_window_scale_factor_change(window.into(), 1.0);
    let deadline = Instant::now() + Duration::from_secs(20);
    while app.update(|cx| window.read(cx).map(|view| view.polling))? {
        if Instant::now() > deadline {
            return Err("Tempo excedido ao carregar a pasta".into());
        }
        std::thread::sleep(Duration::from_millis(5));
        app.advance_clock(Duration::from_millis(15));
        app.run_until_parked();
    }
    // Cenários visuais não gravam preferências nem acionam operações nos arquivos.
    app.update(|cx| {
        window.update(cx, |view, _, cx| -> Result<(), String> {
            view.prefs = preferences::Preferences {
                details,
                grid,
                opaque,
                quality,
                reduce_motion: true,
                ..Default::default()
            };
            if quality == ui::design::Quality::High {
                view.effects.glass = Some(ui::optics::glass().ok_or("Shader indisponível")?);
            }
            view.pages[view.active].grid = grid;
            for name in selection {
                let page = &mut view.pages[view.active];
                let index = view
                    .visible
                    .iter()
                    .position(|&i| page.tab.listing.entries[i].name == name)
                    .ok_or_else(|| format!("Item ausente: {name}"))?;
                view.select(index, true, false);
            }
            if preview && view.pages[view.active].selected.is_none() {
                return Err("Use --preview com --select".into());
            }
            #[cfg(target_os = "linux")]
            if devices {
                view.linux.inventory = crate::linux::inspect(view.pages[0].tab.path.clone());
                view.linux.panel = true;
            }
            #[cfg(target_os = "linux")]
            if save {
                view.linux.picker = crate::linux::picker::Picker::parse("--pick-save");
                view.linux.picker.as_mut().unwrap().name = "rustfiles.zip".into();
            }
            view.settings = settings;
            view.prefs.language = cx.global::<InterfaceLanguage>().0;
            view.preview = preview;
            if transfers {
                use rustfiles::transfer::{Control, Status};
                for (id, from, to, total, bytes, rate) in [
                    (1, "Projects", "Backup", 2000, 1280, 485),
                    (2, "Downloads", "External SSD", 50000, 12000, 320),
                ] {
                    view.jobs.jobs.push(crate::transfers::Job {
                        id,
                        all: false,
                        control: Control::example(Status {
                            name: from.into(),
                            destination: to.into(),
                            item: 1,
                            count: 1,
                            total: total * 1048576,
                            bytes: bytes * 1048576,
                            bytes_per_second: f64::from(rate) * 1048576.,
                            ..Default::default()
                        }),
                    });
                }
            }
            if palette {
                view.product.open = true;
            }
            view.layout =
                ui::design::Layout::new(width as f32, &view.prefs, details && width >= 1000);
            view.scroll_to_selection();
            view.preload_media();
            if radial {
                view.show_radial(point(px(width as f32 * 0.52), px(240.)), cx);
            }
            if menu || compress {
                view.show_menu(point(px(width as f32 * 0.42), px(190.)), cx);
                if compress {
                    view.submenu(ui::panels::Submenu::Compress, cx);
                }
            }
            cx.notify();
            Ok(())
        })
    })??;
    app.run_until_parked();
    app.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))?;
    let frame = app.capture_screenshot(window.into())?;
    std::fs::create_dir_all(".preview")?;
    frame.save(&output)?;
    println!("{}", output.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{preferences, Duration, Explorer, Instant};
    use gpui::{point, px, size, Modifiers, MouseButton};
    #[gpui::test]
    fn filter_and_hidden_state_are_per_tab(cx: &mut gpui::TestAppContext) {
        let root = tempfile::tempdir().unwrap();
        for name in [".alpha", "alpha", "beta"] {
            std::fs::write(root.path().join(name), b"abc").unwrap();
        }
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(root.path().into()));
            app.save = std::sync::mpsc::channel().0;
            app.pages.push(crate::Page::new(root.path().into(), false));
            for page in &mut app.pages {
                let listing = &mut page.tab.listing;
                let deadline = Instant::now() + Duration::from_secs(5);
                while listing.loading {
                    assert!(Instant::now() < deadline);
                    listing.poll();
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
            app.filter_rows();
            app
        });
        cx.simulate_keystrokes("ctrl-f l ctrl-h enter ctrl-a");
        assert_eq!(view.read_with(cx, |a, _| a.pages[0].selection_bytes), 6);
        view.update(cx, |a, cx| a.dispatch(crate::Action::Switch(1), cx));
        assert_eq!(view.read_with(cx, |a, _| a.visible.len()), 2);
        cx.simulate_keystrokes("ctrl-f b enter");
        assert_eq!(view.read_with(cx, |a, _| a.visible.len()), 1);
        view.update(cx, |a, cx| a.dispatch(crate::Action::Switch(0), cx));
        assert_eq!(view.read_with(cx, |a, _| a.visible.len()), 2);
        cx.simulate_keystrokes("ctrl-h");
        assert_eq!(view.read_with(cx, |a, _| a.pages[0].selection_bytes), 3);
        assert_eq!(view.read_with(cx, |a, _| a.visible.len()), 1);
    }

    #[gpui::test]
    fn drag_copies_by_default(cx: &mut gpui::TestAppContext) {
        check_drag(cx, false);
    }

    #[gpui::test]
    fn shift_drag_moves_files(cx: &mut gpui::TestAppContext) {
        check_drag(cx, true);
    }

    fn check_drag(cx: &mut gpui::TestAppContext, moving: bool) {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path();
        std::fs::create_dir(folder.join("destino")).unwrap();
        for name in ["a.txt", "b.txt"] {
            std::fs::write(folder.join(name), name).unwrap();
        }
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(folder.into()));
            app.prefs = preferences::Preferences {
                reduce_motion: true,
                ..Default::default()
            };
            app.save = std::sync::mpsc::channel().0;
            app.pages[0].grid = true;
            let listing = &mut app.pages[0].tab.listing;
            let deadline = Instant::now() + Duration::from_secs(5);
            while listing.loading {
                assert!(Instant::now() < deadline);
                listing.poll();
                std::thread::sleep(Duration::from_millis(1));
            }
            app.filter_rows();
            app
        });
        cx.simulate_resize(size(px(1060.), px(680.)));
        cx.run_until_parked();
        let dest = point(px(310.), px(188.));
        let first = point(px(465.), px(188.));
        let second = point(px(630.), px(188.));
        cx.simulate_click(first, Modifiers::default());
        assert_eq!(
            view.read_with(cx, |app, _| app.pages[0].selected.clone()),
            Some(folder.join("a.txt"))
        );
        cx.simulate_keystrokes("ctrl-1");
        assert!(!view.read_with(cx, |app, _| app.pages[0].grid));
        cx.simulate_keystrokes("ctrl-2");
        assert!(view.read_with(cx, |app, _| app.pages[0].grid));
        cx.simulate_keystrokes("space");
        assert!(view.read_with(cx, |app, _| app.preview));
        cx.simulate_keystrokes("right");
        assert_eq!(
            view.read_with(cx, |app, _| app.pages[0].selected.clone()),
            Some(folder.join("b.txt"))
        );
        cx.simulate_keystrokes("left");
        cx.simulate_keystrokes("escape");
        cx.simulate_click(
            second,
            Modifiers {
                control: true,
                ..Default::default()
            },
        );
        assert_eq!(view.read_with(cx, |app, _| app.pages[0].selection.len()), 2);
        cx.simulate_mouse_down(first, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(
            point(px(445.), px(188.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        let keys = Modifiers {
            shift: moving,
            ..Default::default()
        };
        cx.simulate_modifiers_change(keys);
        cx.simulate_mouse_move(dest, MouseButton::Left, keys);
        cx.simulate_mouse_up(dest, MouseButton::Left, keys);
        cx.run_until_parked();
        for name in ["a.txt", "b.txt"] {
            assert_eq!(folder.join(name).exists(), !moving);
            assert_eq!(
                std::fs::read_to_string(folder.join("destino").join(name)).unwrap(),
                name
            );
        }
    }

    #[gpui::test]
    fn palette_undo_redo_and_batch(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(dir.path().into()));
            app.prefs = Default::default();
            app
        });
        cx.simulate_keystrokes("ctrl-shift-p");
        assert!(view.read_with(cx, |v, _| v.product.open));
        cx.simulate_keystrokes("escape ctrl-n a enter");
        cx.run_until_parked();
        assert!(dir.path().join("a").is_file());
        cx.simulate_keystrokes("ctrl-z");
        cx.run_until_parked();
        assert!(!dir.path().join("a").exists());
        cx.simulate_keystrokes("ctrl-y");
        cx.run_until_parked();
        assert!(dir.path().join("a").is_file());
        cx.simulate_keystrokes("ctrl-shift-f");
        assert!(view.read_with(cx, |v, _| v.pages[0].recursive));
    }

    #[gpui::test]
    fn quick_menu_keyboard_and_language_setting(cx: &mut gpui::TestAppContext) {
        use rustfiles::locale::Language;
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("Nome"), "test").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(root.path().into()));
            app.save = tx;
            let deadline = Instant::now() + Duration::from_secs(5);
            while app.pages[0].tab.listing.loading {
                assert!(Instant::now() < deadline);
                app.pages[0].tab.listing.poll();
                std::thread::yield_now();
            }
            app.filter_rows();
            app.select(0, false, false);
            app
        });
        cx.simulate_keystrokes("shift-f10 up right right enter");
        assert!(
            view.read_with(cx, |v, _| v.editing == Some(crate::Field::Rename)
                && v.draft == "Nome")
        );
        cx.simulate_keystrokes("escape shift-f10 up left enter");
        assert!(view.read_with(cx, |v, _| v.editing == Some(crate::Field::Trash)));
        cx.simulate_keystrokes("escape");
        assert!(root.path().join("Nome").exists());
        for lang in [Language::English, Language::Portuguese, Language::System] {
            view.update(cx, |app, cx| {
                app.dispatch(crate::Action::Language(lang), cx)
            });
            assert_eq!(rx.try_recv().unwrap().language, lang);
            assert_eq!(view.read_with(cx, |v, _| v.prefs.language), lang);
        }
    }
}
