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
    let mut details = false;
    let mut menu = false;
    let mut selection = None;
    while let Some(option) = args.next() {
        match option.as_str() {
            "--details" => details = true,
            "--menu" => menu = true,
            "--select" => selection = Some(args.next().ok_or("Informe o nome após --select")?),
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
        cx.new(|cx| Explorer::new(window, cx, Some(folder)))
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
                ..Default::default()
            };
            if let Some(name) = selection {
                let page = &mut view.pages[view.active];
                let index = page
                    .tab
                    .listing
                    .entries
                    .iter()
                    .position(|entry| entry.name == name)
                    .ok_or_else(|| format!("Item ausente: {name}"))?;
                page.selected = Some(page.tab.listing.entries[index].path.clone());
                page.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            }
            if menu {
                view.show_menu(point(px(width as f32 * 0.42), px(190.)), cx);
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
