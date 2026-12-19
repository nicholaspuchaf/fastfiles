//! Uma transição por janela, sem temporizadores ou cópias da pasta por item.
use super::*;
use std::{collections::HashMap, sync::Arc, time::Instant};

#[derive(Default)]
pub(crate) struct Effects {
    pub(crate) glass: Option<Arc<RenderImage>>,
    requested: bool,
    pub(super) glint: Point<Pixels>,
    motion: Option<Motion>,
}

struct Motion {
    start: Option<Instant>,
    remaining: f32,
    kind: Transition,
}

enum Transition {
    Navigate(f32),
    Layout(f32),
    Reorder(HashMap<usize, usize>),
}

impl Explorer {
    pub(crate) fn start_motion(&mut self, action: &Action) {
        if self.prefs.still() {
            return;
        }
        let page = &self.pages[self.active];
        let kind = match action {
            Action::Open(_) | Action::Forward => Transition::Navigate(1.),
            Action::Back | Action::Up => Transition::Navigate(-1.),
            Action::Grid(grid) if *grid != page.grid => {
                Transition::Layout(if *grid { 1. } else { -1. })
            }
            Action::Sort(_) | Action::Reverse => {
                let scroll = page.scroll.0.borrow().base_handle.clone();
                let (height, cols) = if page.grid {
                    (self.layout.tile_height, self.layout.grid_columns.max(1))
                } else {
                    (ROW_HEIGHTS[self.prefs.density], 1)
                };
                let first = (-f32::from(scroll.offset().y) / height) as usize * cols;
                let count = ((f32::from(scroll.bounds().size.height) / height) as usize + 2) * cols;
                let positions = self
                    .visible
                    .iter()
                    .enumerate()
                    .skip(first)
                    .take(count)
                    .map(|(pos, &id)| (id, pos))
                    .collect();
                Transition::Reorder(positions)
            }
            Action::Switch(_) | Action::Close(_) | Action::New => {
                self.effects.motion = None;
                return;
            }
            _ => return,
        };
        self.effects.motion = Some(Motion {
            start: None,
            remaining: 1.,
            kind,
        });
    }

    pub(super) fn animate_item(
        &self,
        cell: Stateful<Div>,
        pane: usize,
        index: usize,
    ) -> Stateful<Div> {
        let Some(motion) = &self.effects.motion else {
            return cell;
        };
        if pane != self.active {
            return cell;
        }
        let t = motion.remaining;
        let (dx, dy) = match &motion.kind {
            Transition::Navigate(sign) => (14. * sign, 0.),
            Transition::Layout(sign) => (0., 12. * sign),
            Transition::Reorder(old) => {
                let Some(&before) = old.get(&self.visible[index]) else {
                    return cell.opacity(1. - 0.55 * t);
                };
                let cols = if self.pages[pane].grid {
                    self.layout.grid_columns.max(1)
                } else {
                    1
                };
                let x = (before % cols) as f32 - (index % cols) as f32;
                let y = (before / cols) as f32 - (index / cols) as f32;
                (x.clamp(-1., 1.) * 32., y.clamp(-1., 1.) * 24.)
            }
        };
        cell.left(px(dx * t)).top(px(dy * t)).opacity(1. - 0.55 * t)
    }

    pub(super) fn high_glass(&self) -> bool {
        self.prefs.quality == Quality::High && !self.prefs.flat()
    }

    pub(super) fn update_effects(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.high_glass() && !self.effects.requested && self.effects.glass.is_none() {
            self.effects.requested = true;
            let render = cx
                .background_executor()
                .spawn(async { super::optics::glass() });
            cx.spawn(async move |view, cx| {
                let glass = render.await;
                let _ = view.update(cx, |app, cx| {
                    app.effects.glass = glass;
                    cx.notify();
                });
            })
            .detach();
        }
        if self.prefs.still() || cx.reduce_motion() {
            self.effects.motion = None;
            self.effects.glint = Point::default();
            return;
        }
        if !self.high_glass() {
            self.effects.glint = Point::default();
        }
        if self.high_glass() && window.is_window_active() {
            let target = window.mouse_position() - point(px(290.), px(66.));
            let delta = target - self.effects.glint;
            if f32::from(delta.x).abs() + f32::from(delta.y).abs() > 1. {
                self.effects.glint += delta * 0.38;
                window.request_animation_frame();
            }
        }
        let Some(motion) = &mut self.effects.motion else {
            return;
        };
        let listing = &self.pages[self.active].tab.listing;
        if listing.loading && listing.entries.is_empty() {
            return;
        }
        let elapsed = motion
            .start
            .get_or_insert_with(Instant::now)
            .elapsed()
            .as_secs_f32();
        if elapsed >= 0.16 {
            self.effects.motion = None;
        } else {
            motion.remaining = (1. - elapsed / 0.16).powi(3);
            window.request_animation_frame();
        }
    }

    pub(super) fn material_settings(&self, cx: &mut Context<Self>) -> Div {
        let mut themes = bar(36.);
        for (i, (theme, name)) in [
            (Theme::Ocean, "Oceano"),
            (Theme::Forest, "Floresta"),
            (Theme::Plum, "Ameixa"),
        ]
        .into_iter()
        .enumerate()
        {
            themes = themes.child(self.button(
                ("tone", i),
                tr(name).into(),
                Action::Theme(theme),
                self.prefs.theme == theme,
                cx,
            ));
        }
        if self.custom_theme.is_some() {
            themes = themes.child(self.button(
                "custom",
                tr("Meu tema").into(),
                Action::Theme(Theme::Custom),
                self.prefs.theme == Theme::Custom,
                cx,
            ));
        }
        let mut accents = bar(36.)
            .when(!self.layout.narrow, |b| b.child(tr("Destaque")))
            .child(self.button(
                "auto-accent",
                tr("Padrão").into(),
                Action::Accent(None),
                self.prefs.accent.is_none(),
                cx,
            ));
        for (i, color) in [0x6595ff, 0xa78bfa, 0x34d399, 0xf59e0b, 0xf472b6, 0x92969f]
            .into_iter()
            .enumerate()
        {
            accents = accents.child(
                self.control(("accent", i), Action::Accent(Some(color)), true, cx)
                    .size(px(26.))
                    .rounded_full()
                    .when(self.prefs.accent == Some(color), |b| {
                        b.border_1().border_color(rgb(self.style.text))
                    })
                    .child(div().size(px(18.)).rounded_full().bg(rgb(color))),
            );
        }
        let mut quality = bar(36.).when(!self.layout.narrow, |b| b.child(tr("Efeitos")));
        for (i, (q, label)) in [
            (Quality::Fast, "Desempenho"),
            (Quality::Balanced, "Equilibrado"),
            (Quality::High, "Alto"),
        ]
        .into_iter()
        .enumerate()
        {
            quality = quality.child(self.button(
                ("quality", i),
                tr(label).into(),
                Action::Quality(q),
                self.prefs.quality == q,
                cx,
            ));
        }
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(themes)
            .child(accents)
            .child(quality)
    }
}
