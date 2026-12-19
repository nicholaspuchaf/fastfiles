use gpui::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub(crate) enum Theme {
    #[default]
    System,
    Dark,
    Light,
    Ocean,
    Forest,
    Plum,
    Custom,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub(crate) enum Quality {
    Fast,
    #[default]
    Balanced,
    High,
}

impl Theme {
    pub fn palette(self, appearance: WindowAppearance) -> Palette {
        match self {
            Self::Ocean => Palette {
                window: 0x0a1321,
                surface: 0x101f34,
                hover: 0x182c43,
                selected: 0x223e59,
                border: 0x324860,
                accent: 0x76baff,
                ..DARK
            },
            Self::Forest => Palette {
                window: 0x0d1815,
                surface: 0x14241e,
                hover: 0x1f332c,
                selected: 0x28483b,
                border: 0x364f47,
                accent: 0x63e5ad,
                ..DARK
            },
            Self::Plum => Palette {
                window: 0x19111e,
                surface: 0x241929,
                hover: 0x36253c,
                selected: 0x482e51,
                border: 0x52385b,
                accent: 0xf1a8d9,
                ..DARK
            },
            Self::Custom | Self::Dark => DARK,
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

impl Default for Palette {
    fn default() -> Self {
        DARK
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(default)]
pub struct Palette {
    #[serde(skip)]
    pub active: bool,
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
    active: true,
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
    active: true,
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
    pub tile_height: f32,
    pub narrow: bool,
    pub rail: bool,
    pub sidebar: f32,
    pub date: bool,
    pub kind: bool,
    pub search: bool,
}
impl Layout {
    pub fn new(width: f32, prefs: &crate::preferences::Preferences, docked: bool) -> Self {
        let rail = prefs.collapsed || width < 760.;
        let sidebar = if rail {
            48.
        } else if width < 1000. {
            176.
        } else {
            224.
        };
        let available = width - sidebar - if docked { 288. } else { 0. };
        let zoom = f32::from(prefs.zoom) * 16.;
        let widths = prefs.widths;
        let minimum = 210. + widths.size + widths.date;
        Self {
            grid_columns: (((available - 26.) / (138. + zoom)) as usize).max(1),
            tile_height: 132. + zoom,
            narrow: width < 600.,
            rail,
            sidebar,
            date: available >= minimum,
            kind: available >= minimum + widths.kind,
            search: width >= 1000.,
        }
    }
}
pub const ROW_HEIGHTS: [f32; 3] = [30., 24., 38.];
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
        let alpha = if opaque {
            1.
        } else if !self.active {
            0.97
        } else if self.window == LIGHT.window {
            0.92
        } else {
            0.84
        };
        linear_gradient(
            135.,
            linear_color_stop(rgb(self.hover).alpha(alpha), 0.),
            linear_color_stop(rgb(self.window).alpha(alpha), 0.72),
        )
    }
    pub fn panel(self, opaque: bool) -> Background {
        let alpha = if opaque {
            1.
        } else if !self.active {
            0.9
        } else {
            0.70
        };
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
        linear_gradient(
            162.,
            linear_color_stop(rgb(self.selected).alpha(0.84), 0.),
            linear_color_stop(rgb(self.surface).alpha(0.58), 0.65),
        )
    }
}

pub fn appear(element: Div, id: &'static str, ms: u64, reduced: bool) -> AnyElement {
    if reduced {
        return element.into_any_element();
    }
    let animation =
        Animation::new(std::time::Duration::from_millis(ms)).with_easing(|t| 1. - (1. - t).powi(3));
    element
        .with_animation(id, animation, |panel, t| panel.opacity(t))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::Layout;
    #[test]
    fn custom_theme_inherits_missing_colors_and_fast_mode_preserves_switches() {
        let style: super::Palette = serde_json::from_str(r#"{"accent":123456}"#).unwrap();
        assert_eq!(style.accent, 123456);
        assert_eq!(style.text, super::DARK.text);
        let mut prefs = crate::preferences::Preferences {
            quality: super::Quality::Fast,
            ..Default::default()
        };
        assert!(prefs.flat() && prefs.still());
        prefs.quality = super::Quality::Balanced;
        assert!(!prefs.flat() && !prefs.still());
    }

    #[test]
    fn grid_reserves_space_for_sidebar_and_details() {
        let mut prefs = crate::preferences::Preferences::default();
        assert_eq!(Layout::new(320., &prefs, false).grid_columns, 1);
        assert_eq!(Layout::new(1060., &prefs, false).grid_columns, 5);
        assert_eq!(Layout::new(1060., &prefs, true).grid_columns, 3);
        prefs.collapsed = true;
        assert_eq!(Layout::new(1060., &prefs, false).grid_columns, 7);
        prefs.zoom = 4;
        assert_eq!(Layout::new(1060., &prefs, false).grid_columns, 4);
    }
}
