use gpui::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub(crate) enum Theme {
    #[default]
    System,
    Dark,
    Light,
}

impl Theme {
    pub fn palette(self, appearance: WindowAppearance) -> Palette {
        match self {
            Self::Dark => DARK,
            Self::Light => LIGHT,
            Self::System
                if matches!(
                    appearance,
                    WindowAppearance::Light | WindowAppearance::VibrantLight
                ) =>
            {
                LIGHT
            }
            Self::System => DARK,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub window: u32,
    pub surface: u32,
    pub hover: u32,
    pub selected: u32,
    pub border: u32,
    pub text: u32,
    pub secondary: u32,
    pub muted: u32,
    pub accent: u32,
}
pub const DARK: Palette = Palette {
    window: 0x111214,
    surface: 0x191a1d,
    hover: 0x232529,
    selected: 0x303238,
    border: 0x383a40,
    text: 0xf1f2f4,
    secondary: 0xa0a3aa,
    muted: 0x70747c,
    accent: 0xc9abed,
};
const LIGHT: Palette = Palette {
    window: 0xf5f6f8,
    surface: 0xffffff,
    hover: 0xedeff2,
    selected: 0xe0e4ea,
    border: 0xd5d8de,
    text: 0x202124,
    secondary: 0x62666e,
    muted: 0x80848c,
    accent: 0x70439b,
};

#[derive(Default)]
pub struct Layout {
    pub grid_columns: usize,
    pub narrow: bool,
    pub rail: bool,
    pub sidebar: f32,
    pub date: bool,
    pub kind: bool,
    pub search: bool,
}
impl Layout {
    pub fn new(width: f32, collapsed: bool, docked: bool) -> Self {
        let rail = collapsed || width < 760.;
        let sidebar = if rail {
            48.
        } else if width < 1000. {
            176.
        } else {
            224.
        };
        let available = width - sidebar - if docked { 288. } else { 0. };
        Self {
            grid_columns: (((available - 26.) / 138.) as usize).max(1),
            narrow: width < 600.,
            rail,
            sidebar,
            date: available >= 580.,
            kind: available >= 960.,
            search: width >= 1000.,
        }
    }
}
pub const ROW_HEIGHTS: [f32; 3] = [30., 24., 38.];
pub const DATE: f32 = 160.;
pub const KIND: f32 = 140.;
pub const SIZE: f32 = 100.;
pub const LABEL: f32 = 13.;
pub const META: f32 = 12.;

macro_rules! icon {
    ($name:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/lucide/",
            $name,
            ".svg"
        ))
        .as_slice()
    };
}
pub(super) use icon;

pub fn glyph(data: &'static [u8], size: f32) -> Svg {
    svg().data(data).size(px(size)).flex_shrink_0()
}

impl Palette {
    pub fn backdrop(self, opaque: bool) -> Background {
        let alpha = if opaque { 1. } else { 0.88 };
        linear_gradient(
            135.,
            linear_color_stop(rgb(self.hover).alpha(alpha), 0.),
            linear_color_stop(rgb(self.window).alpha(alpha), 0.72),
        )
    }
    pub fn panel(self, opaque: bool) -> Background {
        let alpha = if opaque { 1. } else { 0.73 };
        linear_gradient(
            120.,
            linear_color_stop(rgb(self.surface).alpha(alpha), 0.12),
            linear_color_stop(rgb(self.window).alpha(alpha), 1.),
        )
    }

    pub fn glass(self, opaque: bool) -> Background {
        if opaque {
            return rgb(self.surface).into();
        }
        linear_gradient(162.,
            linear_color_stop(rgb(self.selected).alpha(0.84), 0.),
            linear_color_stop(rgb(self.surface).alpha(0.58), 0.65))
    }
}

pub fn appear(element: Div, id: &'static str, ms: u64, reduced: bool) -> AnyElement {
    if reduced {
        return element.into_any_element();
    }
    let animation = Animation::new(std::time::Duration::from_millis(ms))
        .with_easing(|t| 1. - (1. - t).powi(3));
    element.with_animation(id, animation, |panel, t| panel.opacity(t)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_reserves_space_for_sidebar_and_details() {
        assert_eq!(Layout::new(320., false, false).grid_columns, 1);
        assert_eq!(Layout::new(1060., false, false).grid_columns, 5);
        assert_eq!(Layout::new(1060., false, true).grid_columns, 3);
        assert_eq!(Layout::new(1060., true, false).grid_columns, 7);
    }
}
