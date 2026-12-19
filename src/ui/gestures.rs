use super::*;
use rustfiles::locale::tr;

#[derive(Default)]
pub(crate) struct Gestures {
    resize: Option<Resize>,
    selection: Option<Marquee>,
    zoom_delta: f32,
}

struct Resize {
    start: Pixels,
    column: SortKey,
    width: f32,
}

struct Marquee {
    start: Point<Pixels>,
    end: Point<Pixels>,
    original: HashSet<PathBuf>,
    original_bytes: u64,
}

impl Marquee {
    fn bounds(&self) -> Bounds<Pixels> {
        Bounds::from_corners(
            point(self.start.x.min(self.end.x), self.start.y.min(self.end.y)),
            point(self.start.x.max(self.end.x), self.start.y.max(self.end.y)),
        )
    }
}

impl Explorer {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> Div {
        let page = &self.pages[self.active];
        let c = self.style;
        let widths = self.prefs.widths;
        let mut header = bar(32.)
            .px_3()
            .text_size(px(META))
            .text_color(rgb(c.secondary))
            .border_b_1()
            .border_color(rgb(c.border));
        for (name, column, width, visible) in [
            (tr("Nome"), SortKey::Name, 0., true),
            (
                tr("Data de modificação"),
                SortKey::Modified,
                widths.date,
                self.layout.date,
            ),
            (tr("Tipo"), SortKey::Kind, widths.kind, self.layout.kind),
            (
                tr("Tamanho"),
                SortKey::Size,
                widths.size,
                !self.workspace.hide_sizes,
            ),
        ] {
            if !visible {
                continue;
            }
            let title = if page.sort == column {
                format!("{name} {}", if page.reverse { "↓" } else { "↑" })
            } else {
                name.to_owned()
            };
            let button = self
                .control(name, Action::Sort(column), true, cx)
                .flex_1()
                .min_w_0()
                .justify_start()
                .when(column == SortKey::Size, |button| button.justify_end())
                .child(div().truncate().child(title));
            if column == SortKey::Name {
                header = header.child(button);
                continue;
            }
            // O nome ocupa o espaço restante; arrastar para a esquerda aumenta a coluna.
            let handle = div()
                .id(("resize", column as usize))
                .w(px(8.))
                .h(px(18.))
                .cursor_col_resize()
                .border_l_1()
                .border_color(rgb(c.border))
                .hover(move |el| el.border_color(rgb(c.accent)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, event: &MouseDownEvent, _, cx| {
                        app.gestures.resize = Some(Resize {
                            start: event.position.x,
                            column,
                            width,
                        });
                        cx.notify();
                    }),
                );
            header = header.child(
                div()
                    .flex()
                    .items_center()
                    .w(px(width))
                    .flex_shrink_0()
                    .child(handle)
                    .child(button),
            );
        }
        header
    }

    pub(super) fn begin_selection(
        &mut self,
        event: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page = &mut self.pages[self.active];
        if !event.modifiers.control {
            page.clear_selection();
        }
        self.gestures.selection = Some(Marquee {
            start: event.position,
            end: event.position,
            original: page.selection.clone(),
            original_bytes: page.selection_bytes,
        });
        self.editing = None;
        cx.notify();
    }

    pub(super) fn pointer_moved(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.high_glass()
            && !self.prefs.still()
            && !cx.reduce_motion()
            && window.is_window_active()
        {
            cx.notify();
        }
        if event.pressed_button != Some(MouseButton::Left) {
            self.end_gesture(window, cx);
            return;
        }
        if self.workspace.dragging_divider {
            let available = f32::from(window.viewport_size().width) - self.layout.sidebar - 16.;
            let left = f32::from(event.position.x) - self.layout.sidebar - 4.;
            self.workspace.left_fraction = (left / available.max(1.)).clamp(0.25, 0.75);
            cx.notify();
            return;
        }
        if let Some(resize) = &self.gestures.resize {
            let width = resize.width + f32::from(resize.start - event.position.x);
            let widths = &mut self.prefs.widths;
            match resize.column {
                SortKey::Modified => widths.date = width,
                SortKey::Kind => widths.kind = width,
                SortKey::Size => widths.size = width,
                SortKey::Name => return,
            }
            widths.clamp();
            cx.notify();
            return;
        }
        let columns = self.columns();
        let Some(selection) = &mut self.gestures.selection else {
            return;
        };
        let page = &mut self.pages[self.active];
        let scroll = page.scroll.0.borrow().base_handle.clone();
        let bounds = scroll.bounds();
        selection.end = point(
            event.position.x.clamp(bounds.left(), bounds.right()),
            event.position.y.clamp(bounds.top(), bounds.bottom()),
        );
        let rect = selection.bounds();
        let height = if page.grid {
            self.layout.tile_height
        } else {
            ROW_HEIGHTS[self.prefs.density]
        };
        let origin = bounds.origin + scroll.offset();
        let top = (f32::from(rect.top() - origin.y) / height) as usize;
        let bottom = (f32::from(rect.bottom() - origin.y) / height) as usize;
        page.selection.clone_from(&selection.original);
        page.selection_bytes = selection.original_bytes;
        let mut last = None;
        let cell_width = (f32::from(bounds.size.width) - 8.) / columns as f32;
        // Só percorre as linhas que o retângulo alcança, inclusive após rolagem.
        let start = top * columns;
        let end = ((bottom + 1) * columns).min(self.visible.len());
        for index in start..end {
            if page.grid {
                let left = origin.x + px(8. + cell_width * (index % columns) as f32);
                let right = left + px(cell_width - 8.);
                if rect.right() < left || rect.left() > right {
                    continue;
                }
            }
            page.include_entry(self.visible[index]);
            last = Some(page.tab.listing.entries[self.visible[index]].path.clone());
        }
        page.selected = last.or_else(|| page.selection.iter().next().cloned());
        page.anchor = page.selected.clone();

        cx.notify();
    }

    pub(super) fn end_gesture(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.workspace.dragging_divider = false;
        if self.gestures.resize.take().is_some() {
            let _ = self.save.send(self.prefs.clone());
        }
        if self.gestures.selection.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn selection_box(&self) -> Option<Div> {
        let rect = self.gestures.selection.as_ref()?.bounds();
        let color = rgb(self.style.accent);
        Some(
            div()
                .absolute()
                .left(rect.origin.x)
                .top(rect.origin.y)
                .w(rect.size.width)
                .h(rect.size.height)
                .border_1()
                .border_color(color)
                .bg(color.alpha(0.14)),
        )
    }

    pub(super) fn zoom_listener(&self, cx: &Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        // Intercepta Ctrl+roda antes que a lista virtualizada consuma o evento.
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, _, cx| {
                    if !phase.capture()
                        || !event.modifiers.control
                        || !bounds.contains(&event.position)
                    {
                        return;
                    }
                    cx.stop_propagation();
                    let _ = view.update(cx, |app, cx| {
                        let step = match event.delta {
                            ScrollDelta::Lines(delta) if delta.y == 0. => return,
                            ScrollDelta::Lines(delta) => delta.y.signum(),
                            ScrollDelta::Pixels(delta) => {
                                app.gestures.zoom_delta += f32::from(delta.y);
                                if app.gestures.zoom_delta.abs() < 32. {
                                    return;
                                }
                                std::mem::take(&mut app.gestures.zoom_delta).signum()
                            }
                        };
                        let next = (app.prefs.zoom + step as i8).clamp(-2, 4);
                        if app.prefs.zoom != next {
                            app.prefs.zoom = next;
                            let _ = app.save.send(app.prefs.clone());
                            cx.notify();
                        }
                    });
                });
            },
        )
        .absolute()
        .size_full()
    }
}

#[cfg(all(test, feature = "screenshot"))]
mod tests {
    use super::Explorer;
    use crate::preferences::Preferences;
    use gpui::{point, px, size, Modifiers, MouseButton, ScrollDelta, ScrollEvent};
    use std::time::{Duration, Instant};

    #[gpui::test]
    fn select_with_rectangle_and_zoom_grid(cx: &mut gpui::TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        for name in ["a", "b", "c"] {
            std::fs::write(folder.path().join(name), b"123").unwrap();
        }
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut app = Explorer::new(window, cx, Some(folder.path().into()));
            app.prefs = Preferences {
                reduce_motion: true,
                ..Default::default()
            };
            app.save = std::sync::mpsc::channel().0;
            app.pages[0].grid = false;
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
        for grid in [false, true] {
            if grid {
                cx.simulate_keystrokes("ctrl-2");
                cx.run_until_parked();
            }
            let bounds = view.read_with(cx, |app, _| {
                app.pages[0].scroll.0.borrow().base_handle.bounds()
            });
            let start = bounds.origin + point(px(3.), px(8.));
            let end = bounds.origin + point(px(215.), px(44.));
            cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
            assert_eq!(
                view.read_with(cx, |app, _| app.pages[0].selection.len()),
                2,
                "grid={grid}"
            );
            assert_eq!(view.read_with(cx, |app, _| app.pages[0].selection_bytes), 6);
            if !grid {
                let grip = point(bounds.right() - px(108.), bounds.top() - px(16.));
                let wider = grip - point(px(20.), px(0.));
                cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::default());
                cx.simulate_mouse_move(wider, MouseButton::Left, Modifiers::default());
                cx.simulate_mouse_up(wider, MouseButton::Left, Modifiers::default());
                assert_eq!(view.read_with(cx, |app, _| app.prefs.widths.size), 120.);
            } else {
                cx.simulate_event(ScrollEvent {
                    position: end,
                    delta: ScrollDelta::Lines(point(0., 1.)),
                    modifiers: Modifiers {
                        control: true,
                        ..Default::default()
                    },
                    touch_phase: Default::default(),
                    source: Default::default(),
                });
                assert_eq!(view.read_with(cx, |app, _| app.prefs.zoom), 1);
            }
        }
    }
}
