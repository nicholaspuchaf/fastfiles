// Cenário da janela real. Cada amostra termina no callback de quadro seguinte
// do GPUI. Isso inclui a cadência do compositor, sem alegar medir o scanout.
use super::*;
#[cfg(unix)]
use rustix::time::{clock_gettime, ClockId};
use std::time::Instant;

const FRAMES: usize = 120;

#[cfg(unix)]
fn cpu_seconds() -> f64 {
    let time = clock_gettime(ClockId::ProcessCPUTime);
    time.tv_sec as f64 + time.tv_nsec as f64 / 1e9
}

fn resident_mib() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let rss = status
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))?;
    Some(rss.split_whitespace().next()?.parse::<f64>().ok()? / 1024.)
}

fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.
}

pub struct Profile {
    start: Instant,
    window_ms: Option<f64>,
    first_items_ms: Option<f64>,
    last_draw: Option<Instant>,
    frames: Vec<f64>,
    input: Vec<f64>,
    processing: Vec<f64>,
}

impl Profile {
    pub fn start(start: Instant, window: &mut Window, cx: &mut Context<Explorer>) {
        let profile = Self {
            start,
            window_ms: None,
            first_items_ms: None,
            last_draw: None,
            frames: vec![],
            input: vec![],
            processing: vec![],
        };
        cx.on_next_frame(window, move |app, window, cx| profile.tick(app, window, cx));
    }

    fn tick(mut self, app: &mut Explorer, window: &mut Window, cx: &mut Context<Explorer>) {
        self.window_ms.get_or_insert_with(|| ms(self.start));
        if !app.visible.is_empty() {
            self.first_items_ms.get_or_insert_with(|| ms(self.start));
        }
        if !app.polling {
            if app.pages[0].tab.listing.error.is_some()
                || (self.frames.is_empty() && app.visible.len() < 100)
            {
                eprintln!("Use --bench-ui com uma pasta legível de pelo menos 100 itens visíveis.");
                cx.quit();
                return;
            }
            if let Some(last) = self.last_draw.take() {
                self.frames.push(ms(last));
            }
            if self.frames.len() == FRAMES {
                if self.input.len() == 24 {
                    self.idle(app, window, cx);
                    return;
                }
                // Exercita a mesma entrada de teclado usada em Ctrl+F.
                app.editing = Some(Field::Filter);
                let mut keystroke = Keystroke::parse("backspace").unwrap();
                if self.input.len().is_multiple_of(2) {
                    keystroke = Keystroke {
                        key: "7".into(),
                        key_char: Some("7".into()),
                        ..Default::default()
                    };
                }
                let event = KeyDownEvent {
                    keystroke,
                    is_held: false,
                    prefer_character_input: false,
                };
                let start = Instant::now();
                app.key(&event, window, cx);
                self.processing.push(ms(start));
                cx.on_next_frame(window, move |app, window, cx| {
                    self.input.push(ms(start));
                    self.tick(app, window, cx);
                });
                return;
            }
            let index = (self.frames.len() + 1) * (app.visible.len() - 1) / FRAMES;
            self.last_draw = Some(Instant::now());
            app.pages[0]
                .scroll
                .scroll_to_item(index, ScrollStrategy::Top);
            cx.notify();
        }
        cx.on_next_frame(window, move |app, window, cx| self.tick(app, window, cx));
    }

    fn idle(self, app: &Explorer, window: &Window, cx: &mut Context<Explorer>) {
        let bounds = window.viewport_size();
        let items = app.visible.len();
        let quality = app.prefs.quality;
        let shader_ready = app.effects.glass.is_some();
        cx.spawn(async move |_, cx| {
            // Aguardar o último quadro antes de medir a janela parada.
            cx.background_executor()
                .timer(Duration::from_millis(350))
                .await;
            let cpu = cpu_seconds();
            let start = Instant::now();
            cx.background_executor().timer(Duration::from_secs(3)).await;
            let cpu_pct = 100. * (cpu_seconds() - cpu) / start.elapsed().as_secs_f64();
            let result = serde_json::json!({
                "quality":quality,"shader_ready":shader_ready,
                "items":items,"width":f32::from(bounds.width),"height":f32::from(bounds.height),
                "window_ms":self.window_ms,"first_items_ms":self.first_items_ms,
                "scroll_ms":self.frames,"filter_ms":self.input,"handler_ms":self.processing,
                "idle_cpu_pct":cpu_pct,"rss_mib":resident_mib()
            });
            println!("{result}");
            cx.update(|cx| cx.quit());
        })
        .detach();
    }
}

#[cfg(windows)]
fn cpu_seconds() -> f64 {
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::Threading::{GetCurrentProcess, GetProcessTimes},
    };
    let [mut start, mut end, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: os quatro buffers são distintos e vivem durante a chamada.
    if unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut start,
            &mut end,
            &mut kernel,
            &mut user,
        )
    } == 0
    {
        return f64::NAN;
    }
    let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    (ticks(kernel) + ticks(user)) as f64 / 1e7
}
