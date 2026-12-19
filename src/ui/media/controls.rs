use super::*;
use player::{Clip, Playback};

#[derive(Clone, Copy)]
pub(crate) enum Control {
    Zoom(i8),
    Page(i32),
    Slides,
    Play,
    Seek(i32),
    Volume(i8),
}
use Control::*;

#[derive(Default)]
pub(super) struct Direct {
    key: Option<Key>,
    pub page: u32,
    zoom: i8,
    offset: Point<Pixels>,
    drag: Option<Point<Pixels>>,
    slides: Option<Task<()>>,
    timer: Option<Task<()>>,
    playing: Option<Playback>,
    frame: Option<Arc<RenderImage>>,
    position: f64,
    volume: u8,
    error: bool,
}

impl Direct {
    fn reset_view(&mut self) {
        self.offset = Default::default();
        self.drag = None;
        self.zoom = 0;
    }
    fn replace_frame(&mut self, frame: Option<Arc<RenderImage>>, cx: &mut Context<Explorer>) {
        if let Some(old) = std::mem::replace(&mut self.frame, frame) {
            cx.drop_image(old, None);
        }
    }
    fn pause(&mut self) {
        self.timer = None;
        if let Some(play) = self.playing.take() {
            self.position = play.position()
        }
    }
}

impl Explorer {
    pub(crate) fn close_media(&mut self, cx: &mut Context<Self>) {
        let d = &mut self.media.direct;
        if d.key.is_some() {
            d.replace_frame(None, cx);
            *d = Direct::default();
        }
    }
    pub(super) fn sync_preview(&mut self, key: &Key, cx: &mut Context<Self>) {
        let d = &mut self.media.direct;
        if d.key.as_ref() != Some(key) {
            let slides = d.slides.take().filter(|_| is_image(&key.path));
            let volume = if d.key.is_some() { d.volume } else { 70 };
            d.replace_frame(None, cx);
            *d = Direct {
                key: Some(key.clone()),
                page: 1,
                volume,
                slides,
                ..Default::default()
            };
        }
    }
    pub(crate) fn direct_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let cmd = match key {
            "+" | "=" => Zoom(1),
            "-" => Zoom(-1),
            "0" => Zoom(0),
            "pageup" => Page(-1),
            "pagedown" => Page(1),
            "s" => Slides,
            "enter" => Play,
            _ => return,
        };
        self.direct(cmd, cx);
    }
    pub(crate) fn direct(&mut self, cmd: Control, cx: &mut Context<Self>) {
        let d = &mut self.media.direct;
        let Some(mut key) = d.key.clone() else { return };
        key.page = d.page;
        let data = self.media.cache.get(&key);
        match cmd {
            Zoom(step) => {
                d.zoom = (d.zoom + step).clamp(0, 10);
                if step == 0 || d.zoom == 0 {
                    d.reset_view()
                }
            }
            Page(step) => {
                if let Some(Content::Pdf(_, pages)) = data {
                    d.page = d.page.saturating_add_signed(step).clamp(1, (*pages).max(1));
                    d.reset_view();
                }
            }
            Slides if is_image(&key.path) => {
                if d.slides.take().is_none() {
                    d.slides = Some(cx.spawn(async move |view, cx| loop {
                        cx.background_executor().timer(Duration::from_secs(4)).await;
                        if view.update(cx, |app, cx| app.next_slide(cx)).is_err() {
                            break;
                        }
                    }));
                }
            }
            Slides => return,
            Play | Seek(_) | Volume(_) => {
                let Some(Content::Clip(clip)) = data else {
                    return;
                };
                let running = d.playing.is_some();
                d.pause();
                d.error = false;
                match cmd {
                    Seek(seconds) => {
                        d.position = (d.position + seconds as f64).clamp(0., clip.duration);
                        d.replace_frame(None, cx);
                    }
                    Volume(delta) => d.volume = d.volume.saturating_add_signed(delta).min(100),
                    _ => {}
                }
                let resume = match cmd {
                    Play => !running,
                    Seek(_) => running && d.position < clip.duration,
                    _ => running,
                };
                if resume {
                    if d.position >= clip.duration {
                        d.position = 0.;
                        d.replace_frame(None, cx)
                    }
                    d.playing = Playback::start(&key, clip, d.position, d.volume);
                    d.error = d.playing.is_none();
                    if !d.error {
                        let duration = clip.duration;
                        let interval = Duration::from_millis(if clip.video { 20 } else { 160 });
                        d.timer = Some(cx.spawn(async move |view, cx| loop {
                            cx.background_executor().timer(interval).await;
                            if !matches!(
                                view.update(cx, |app, cx| app.tick(duration, cx)),
                                Ok(true)
                            ) {
                                break;
                            }
                        }));
                    }
                }
            }
        }
        cx.notify();
    }
    fn tick(&mut self, duration: f64, cx: &mut Context<Self>) -> bool {
        let d = &mut self.media.direct;
        let Some(play) = d.playing.as_mut() else {
            return false;
        };
        d.position = play.position().min(duration);
        d.error = play.failed();
        let frame = play.frame();
        if let Some(frame) = frame {
            d.replace_frame(Some(frame), cx)
        }
        if d.error || d.position >= duration {
            d.playing = None;
            if d.error {
                d.position = 0.
            }
        }
        cx.notify();
        d.playing.is_some()
    }

    fn next_slide(&mut self, cx: &mut Context<Self>) {
        let page = &self.pages[self.active];
        let Some(current) = page.position(&self.visible, page.selected.as_ref()) else {
            return;
        };
        let count = self.visible.len();
        for step in 1..count {
            let row = (current + step) % count;
            let item = &page.tab.listing.entries[self.visible[row]];
            if !item.is_dir && is_image(&item.path) && item.size <= IMAGE_BYTES {
                self.select(row, false, false);
                self.scroll_to_selection();
                cx.notify();
                return;
            }
        }
        self.media.direct.slides = None;
        cx.notify();
    }

    fn media_button(
        &self,
        id: &'static str,
        label: &str,
        cmd: Control,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.button(id, label.to_owned(), Action::Direct(cmd), false, cx)
            .flex_shrink_0()
    }

    pub(super) fn canvas(
        &self,
        image: Arc<RenderImage>,
        pages: Option<u32>,
        slides: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let d = &self.media.direct;
        let zoom = 1.25_f32.powi(d.zoom.into());
        let origin = relative((1. - zoom) / 2.);
        let mut tools = bar(36.)
            .justify_center()
            .child(self.media_button("out", "−", Zoom(-1), cx))
            .child(self.media_button("fit", &format!("{:.0}%", zoom * 100.), Zoom(0), cx))
            .child(self.media_button("in", "+", Zoom(1), cx));
        if let Some(total) = pages {
            tools = tools
                .child(self.media_button("back-page", "‹", Page(-1), cx))
                .child(format!("{} / {}", d.page, total))
                .child(self.media_button("next-page", "›", Page(1), cx))
        }
        if slides {
            tools = tools.child(self.media_button(
                "slides",
                tr(if d.slides.is_some() {
                    "Parar slides"
                } else {
                    "Apresentação"
                }),
                Slides,
                cx,
            ))
        }
        let viewport = div()
            .flex_1()
            .min_h_0()
            .relative()
            .overflow_hidden()
            .when(d.zoom > 0, |v| v.cursor_move())
            .on_scroll(cx.listener(|app, e: &ScrollEvent, _, cx| {
                let y = match e.delta {
                    ScrollDelta::Lines(p) => p.y,
                    ScrollDelta::Pixels(p) => f32::from(p.y),
                };
                if y != 0. {
                    app.direct(Zoom(if y > 0. { 1 } else { -1 }), cx)
                }
                cx.stop_propagation();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, e: &MouseDownEvent, _, cx| {
                    app.media.direct.drag = Some(e.position);
                    cx.stop_propagation();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|app, _, _, _| app.media.direct.drag = None),
            )
            .on_mouse_move(cx.listener(|app, e: &MouseMoveEvent, _, cx| {
                let d = &mut app.media.direct;
                if e.pressed_button != Some(MouseButton::Left) {
                    d.drag = None;
                    return;
                }
                if d.zoom > 0 {
                    if let Some(last) = d.drag.replace(e.position) {
                        d.offset += e.position - last;
                        cx.notify()
                    }
                }
            }))
            .child(
                div()
                    .absolute()
                    .size_full()
                    .left(d.offset.x)
                    .top(d.offset.y)
                    .child(
                        img(image)
                            .absolute()
                            .left(origin)
                            .top(origin)
                            .w(relative(zoom))
                            .h(relative(zoom))
                            .object_fit(ObjectFit::Contain),
                    ),
            );
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(viewport)
            .child(tools)
    }

    pub(super) fn clip_view(&self, clip: Clip, cx: &mut Context<Self>) -> Div {
        let d = &self.media.direct;
        let time = |t: f64| format!("{}:{:02}", t as u64 / 60, t as u64 % 60);
        let mut view = div()
            .flex_1()
            .min_h_0()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .bg(rgb(0x10131a))
            .text_color(rgb(0xdce6ff));
        if let Some(image) = d.frame.clone().or(clip.poster) {
            view = view.child(
                img(image)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Contain),
            );
        } else {
            view = view.text_3xl().child(if clip.video { "▶" } else { "♫" });
        }
        let mut tools = bar(36.)
            .justify_center()
            .child(self.media_button("rewind", "−10 s", Seek(-10), cx))
            .child(self.media_button(
                "play",
                tr(if d.playing.is_some() {
                    "Pausar"
                } else {
                    "Reproduzir"
                }),
                Play,
                cx,
            ))
            .child(self.media_button("forward", "+10 s", Seek(10), cx))
            .child(format!("{} / {}", time(d.position), time(clip.duration)));
        if clip.audio {
            tools = tools
                .child(self.media_button("quieter", "−", Volume(-10), cx))
                .child(format!("♫ {}%", d.volume))
                .child(self.media_button("louder", "+", Volume(10), cx))
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(view)
            .child(
                div().h(px(4.)).bg(rgb(self.style.selected)).child(
                    div()
                        .h_full()
                        .w(relative((d.position / clip.duration) as f32))
                        .bg(rgb(0x80abff)),
                ),
            )
            .when(
                d.error || d.playing.as_ref().is_some_and(|p| p.muted),
                |v| v.child(tr("Falha na reprodução · verifique FFmpeg e FFplay")),
            )
            .child(tools)
    }
}

#[cfg(all(test, feature = "screenshot"))]
mod tests {
    use super::{Duration, Explorer};
    #[gpui::test]
    fn preview_keys_and_slides(cx: &mut gpui::TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        for name in ["a.png", "b.txt", "c.png"] {
            let path = folder.path().join(name);
            if name.ends_with("png") {
                image::RgbImage::new(10, 10).save(path).unwrap()
            } else {
                std::fs::write(path, "test").unwrap()
            }
        }
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(folder.path().into()));
            app.prefs.reduce_motion = true;
            app.save = std::sync::mpsc::channel().0;
            let listing = &mut app.pages[0].tab.listing;
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while listing.loading {
                assert!(std::time::Instant::now() < deadline);
                listing.poll();
                std::thread::sleep(Duration::from_millis(1));
            }
            app.filter_rows();
            app.select(0, false, false);
            app
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("space");
        cx.run_until_parked();
        cx.simulate_keystrokes("=");
        assert_eq!(view.read_with(cx, |a, _| a.media.direct.zoom), 1);
        cx.simulate_keystrokes("s");
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_secs(4));
        cx.run_until_parked();
        view.read_with(cx, |a, _| {
            assert!(a.preview_entry().unwrap().path.ends_with("c.png"));
            assert_eq!(a.media.direct.zoom, 0);
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        view.read_with(cx, |a, _| {
            assert!(a.media.direct.slides.is_none() && !a.preview)
        });
    }
}
