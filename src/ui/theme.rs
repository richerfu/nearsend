//! Responsive shadcn-aligned theme tokens for HarmonyOS.

use gpui::{hsla, rgb, Anchor, App, Hsla, WindowAppearance};
use gpui_component::theme::{Theme, ThemeMode as ComponentThemeMode};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::System => "跟随系统",
            Self::Light => "浅色",
            Self::Dark => "深色",
        }
    }

    pub(crate) fn resolve(self, appearance: WindowAppearance) -> ComponentThemeMode {
        match self {
            Self::System => appearance.into(),
            Self::Light => ComponentThemeMode::Light,
            Self::Dark => ComponentThemeMode::Dark,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ColorMode {
    #[default]
    System,
    LocalSend,
    Oled,
    Custom,
}

impl ColorMode {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::System => "NearSend",
            Self::LocalSend => "LocalSend",
            Self::Oled => "OLED",
            Self::Custom => "自定义",
        }
    }
}

pub(crate) const ACCENT_PRESETS: &[(&str, u32)] = &[
    ("绿色", 0x5CA34B),
    ("青色", 0x009688),
    ("蓝色", 0x2563EB),
    ("紫色", 0x7C3AED),
    ("橙色", 0xEA580C),
    ("粉色", 0xDB2777),
];

/// Theme accents are opaque RGB colors. Validate before parsing so malformed
/// persisted values (including non-ASCII input) cannot panic or reset settings.
pub(crate) fn parse_accent_color(value: &str) -> Option<Hsla> {
    let value = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if !matches!(value.len(), 3 | 6) || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let mut color = u32::from_str_radix(value, 16).ok()?;
    if value.len() == 3 {
        color = ((color & 0xF00) << 8 | (color & 0xF0) << 4 | color & 0xF) * 17;
    }
    Some(rgb(color).into())
}

pub(crate) fn accent_color_hex(color: Hsla) -> String {
    let color = color.to_rgb();
    format!(
        "#{:02X}{:02X}{:02X}",
        (color.r * 255.).round() as u8,
        (color.g * 255.).round() as u8,
        (color.b * 255.).round() as u8,
    )
}

fn luminance(color: Hsla) -> f32 {
    let color = color.to_rgb();
    let linear = |channel: f32| {
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

const WHITE_INK_LUMA: f32 = 1.0;
const DARK_INK_LIGHTNESS: f32 = 0.06;

fn contrast_ratio(l1: f32, l2: f32) -> f32 {
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}

fn white_ink() -> Hsla {
    hsla(0., 0., 1., 1.)
}

fn dark_ink() -> Hsla {
    hsla(0., 0., DARK_INK_LIGHTNESS, 1.)
}

fn max_lightness_for_white(h: f32, s: f32, target_contrast: f32) -> f32 {
    let mut lo = 0.05_f32;
    let mut hi = 0.75_f32;
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if contrast_ratio(luminance(hsla(h, s, mid, 1.)), WHITE_INK_LUMA) >= target_contrast {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

fn min_lightness_for_dark_ink(h: f32, s: f32, target_contrast: f32) -> f32 {
    let ink_lum = luminance(dark_ink());
    let mut lo = 0.35_f32;
    let mut hi = 0.92_f32;
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if contrast_ratio(luminance(hsla(h, s, mid, 1.)), ink_lum) >= target_contrast {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ResolvedPrimaryPalette {
    pub primary: Hsla,
    pub hover: Hsla,
    pub active: Hsla,
    pub foreground: Hsla,
}

/// Resolves an accessible primary button/accent palette from any seed color.
///
/// Rich brand & accent colors (greens, teals, blues, purples, oranges, pinks)
/// use crisp white text while adjusting fill lightness only as much as needed
/// to clear WCAG AA (>= 4.5:1) across normal/hover/active states.
/// Naturally bright custom choices (yellows, limes, pastels, light grays) stay
/// vivid and switch to refined deep-charcoal ink (`#0F0F0F`) instead of turning
/// muddy.
pub(crate) fn resolve_primary_palette(seed: Hsla, dark: bool) -> ResolvedPrimaryPalette {
    let seed_lum = luminance(seed);
    let h_deg = seed.h.rem_euclid(1.0) * 360.0;
    let is_yellow_lime = (40.0..=92.0).contains(&h_deg) && seed.l >= 0.44 && seed.s >= 0.35;
    let is_light_pastel = seed_lum >= 0.56 || (seed.l >= 0.72 && seed_lum >= 0.45);
    let use_dark_ink = is_yellow_lime || is_light_pastel;

    if use_dark_ink {
        let min_l = min_lightness_for_dark_ink(seed.h, seed.s, 5.2);
        let lower = if dark { min_l.max(0.54) } else { min_l };
        let upper = 0.78_f32.max(lower);
        let l = seed.l.clamp(lower, upper);
        let hover_l = (l + 0.04).min(0.92);
        let active_l = (l + 0.08).min(0.95);
        ResolvedPrimaryPalette {
            primary: hsla(seed.h, seed.s, l, 1.),
            hover: hsla(seed.h, seed.s, hover_l, 1.),
            active: hsla(seed.h, seed.s, active_l, 1.),
            foreground: dark_ink(),
        }
    } else {
        let max_l = max_lightness_for_white(seed.h, seed.s, 4.65);
        let lower = if dark {
            0.36_f32.min(max_l)
        } else {
            0.24_f32.min(max_l)
        };
        let l = seed.l.clamp(lower, max_l);
        let hover_l = (l - 0.04).max(0.08);
        let active_l = (l - 0.08).max(0.06);
        ResolvedPrimaryPalette {
            primary: hsla(seed.h, seed.s, l, 1.),
            hover: hsla(seed.h, seed.s, hover_l, 1.),
            active: hsla(seed.h, seed.s, active_l, 1.),
            foreground: white_ink(),
        }
    }
}

pub(crate) fn accent_foreground(color: Hsla) -> Hsla {
    if luminance(color) > 0.36 {
        dark_ink()
    } else {
        white_ink()
    }
}

/// Mobile-first spacing constants
pub mod spacing {
    use gpui::px;

    #[allow(dead_code)]
    pub const XS: gpui::Pixels = px(4.);
    pub const SM: gpui::Pixels = px(8.);
    pub const MD: gpui::Pixels = px(16.);
    #[allow(dead_code)]
    pub const LG: gpui::Pixels = px(24.);
    #[allow(dead_code)]
    pub const XL: gpui::Pixels = px(32.);
    pub const PAGE: gpui::Pixels = px(16.);
    #[allow(dead_code)]
    pub const SECTION: gpui::Pixels = px(20.);
}

/// Corner radii (shadcn-like)
pub mod radius {
    use gpui::px;

    #[allow(dead_code)]
    pub const SM: gpui::Pixels = px(8.);
    pub const MD: gpui::Pixels = px(12.);
    pub const LG: gpui::Pixels = px(16.);
    pub const FULL: gpui::Pixels = px(999.);
}

/// Mobile-first sizing constants
pub mod sizing {
    use gpui::px;

    #[allow(dead_code)]
    pub const BUTTON_HEIGHT: gpui::Pixels = px(44.);
    pub const CARD_PADDING: gpui::Pixels = px(14.);
    #[allow(dead_code)]
    pub const CARD_BORDER_RADIUS: gpui::Pixels = px(16.);
    pub const TAB_BAR_HEIGHT: gpui::Pixels = px(58.);
    pub const HEADER_HEIGHT: gpui::Pixels = px(52.);
    pub const ICON_BUTTON: gpui::Pixels = px(40.);
    pub const TOUCH: gpui::Pixels = px(44.);
    pub const SIDEBAR_WIDTH: gpui::Pixels = px(236.);
    pub const SIDEBAR_WIDTH_DESKTOP: gpui::Pixels = px(220.);
    pub const SIDEBAR_COLLAPSED_WIDTH: gpui::Pixels = px(68.);
    pub const SIDEBAR_COLLAPSED_WIDTH_DESKTOP: gpui::Pixels = px(64.);
}

/// Brand green from the NearSend logo.
pub fn brand_primary() -> Hsla {
    hsla(113.0 / 360.0, 0.42, 0.44, 1.0)
}

pub(crate) struct NearSendTheme {
    mode: ThemeMode,
    color_mode: ColorMode,
    seed: Hsla,
}

impl NearSendTheme {
    pub(crate) fn new(mode: ThemeMode, color_mode: ColorMode, custom_color: &str) -> Self {
        let seed = match color_mode {
            ColorMode::System => brand_primary(),
            ColorMode::LocalSend | ColorMode::Oled => rgb(0x009688).into(),
            ColorMode::Custom => parse_accent_color(custom_color).unwrap_or_else(brand_primary),
        };
        Self {
            mode,
            color_mode,
            seed,
        }
    }

    pub(crate) fn seed(&self) -> Hsla {
        self.seed
    }

    pub(crate) fn apply(&self, appearance: WindowAppearance, cx: &mut App) {
        let mode = self.mode.resolve(appearance);
        // Reload the base palette so leaving OLED/custom never retains old colors.
        Theme::change(mode, None, cx);
        Theme::update(cx, |theme| self.apply_colors(theme));
    }

    fn apply_colors(&self, theme: &mut Theme) {
        let dark = theme.is_dark();
        let resolved = resolve_primary_palette(self.seed, dark);
        let primary = resolved.primary;
        let on_primary = resolved.foreground;
        let hover = resolved.hover;
        let active = resolved.active;
        let tint = hsla(
            self.seed.h,
            self.seed.s * 0.3,
            if dark { 0.2 } else { 0.94 },
            1.,
        );

        theme.radius = radius::MD;
        theme.radius_lg = radius::LG;
        theme.primary = primary;
        theme.primary_hover = hover;
        theme.primary_active = active;
        theme.primary_foreground = on_primary;
        theme.button_primary = primary;
        theme.button_primary_hover = hover;
        theme.button_primary_active = active;
        theme.button_primary_foreground = on_primary;
        theme.ring = primary;
        theme.progress_bar = primary;
        theme.slider_bar = primary;
        theme.caret = primary;
        theme.link = primary;
        theme.link_hover = hover;
        theme.link_active = active;
        theme.selection = primary.opacity(0.25);
        theme.accent = tint;
        theme.accent_foreground = theme.foreground;
        theme.list_active = tint;
        theme.list_active_border = primary;
        theme.table_active = tint;
        theme.table_active_border = primary;
        theme.sidebar_primary = primary;
        theme.sidebar_primary_foreground = on_primary;
        theme.sidebar_accent = tint;
        theme.sidebar_accent_foreground = theme.foreground;
        if self.color_mode == ColorMode::Oled && dark {
            theme.background = hsla(0., 0., 0., 1.);
            theme.sidebar = theme.background;
            theme.muted = hsla(0., 0., 0.06, 1.);
        }
        // Keep these application defaults when brightness is changed.
        theme.overlay = hsla(0., 0., 0., 0.58);
        theme.notification.placement = Anchor::BottomCenter;
        theme.notification.margins.bottom = gpui::px(72.);
        // Clipped dialog bodies cannot paint an outer focus ring.
        theme.focus_ring = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_system_appearance_only_when_requested() {
        for appearance in [WindowAppearance::Light, WindowAppearance::Dark] {
            assert!(ThemeMode::System.resolve(appearance) == ComponentThemeMode::from(appearance));
            assert!(ThemeMode::Light.resolve(appearance) == ComponentThemeMode::Light);
            assert!(ThemeMode::Dark.resolve(appearance) == ComponentThemeMode::Dark);
        }
    }

    #[test]
    fn accepts_rgb_colors_and_rejects_malformed_input() {
        for (input, expected) in [
            (" #aBc ", "#AABBCC"),
            ("2563eb", "#2563EB"),
            ("#000", "#000000"),
            ("#fff", "#FFFFFF"),
        ] {
            assert_eq!(
                accent_color_hex(parse_accent_color(input).unwrap()),
                expected
            );
        }
        for input in [
            "",
            "#",
            "#12",
            "#12345",
            "#12345678",
            "#gggggg",
            "蓝色",
            "é1234",
            "##123456",
        ] {
            assert!(parse_accent_color(input).is_none(), "accepted {input:?}");
        }
    }

    #[test]
    fn invalid_saved_color_falls_back_without_affecting_the_mode() {
        let theme = NearSendTheme::new(ThemeMode::Dark, ColorMode::Custom, "损坏的颜色");
        assert_eq!(theme.seed(), brand_primary());
        assert!(theme.mode == ThemeMode::Dark);
    }

    #[test]
    fn oled_uses_black_only_in_dark_mode() {
        let settings = NearSendTheme::new(ThemeMode::System, ColorMode::Oled, "");
        let mut light = Theme::default();
        let background = light.background;
        settings.apply_colors(&mut light);
        assert_eq!(light.background, background);
        let mut dark = Theme::default();
        dark.mode = ComponentThemeMode::Dark;
        settings.apply_colors(&mut dark);
        assert_eq!(dark.background, hsla(0., 0., 0., 1.));
    }

    #[test]
    fn custom_accents_reach_controls_and_keep_button_text_readable() {
        for r in (0..=255).step_by(51) {
            for g in (0..=255).step_by(51) {
                for b in (0..=255).step_by(51) {
                    let value = format!("#{r:02X}{g:02X}{b:02X}");
                    let settings = NearSendTheme::new(ThemeMode::System, ColorMode::Custom, &value);
                    for mode in [ComponentThemeMode::Light, ComponentThemeMode::Dark] {
                        let mut theme = Theme::default();
                        theme.mode = mode;
                        settings.apply_colors(&mut theme);
                        assert_eq!(theme.primary, theme.button_primary);
                        assert_eq!(theme.primary, theme.progress_bar);
                        assert_eq!(theme.primary, theme.slider_bar);
                        assert_eq!(theme.primary, theme.ring);
                        for background in [theme.primary, theme.primary_hover, theme.primary_active]
                        {
                            let a = luminance(background);
                            let b = luminance(theme.primary_foreground);
                            let contrast = contrast_ratio(a, b);
                            assert!(contrast >= 4.5, "{value}: button text contrast {contrast}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn brand_and_preset_accents_use_white_text_while_bright_yellow_keeps_dark_ink() {
        for seed in [
            brand_primary(),
            rgb(0x5CA34B).into(),
            rgb(0x009688).into(),
            rgb(0x2563EB).into(),
            rgb(0x7C3AED).into(),
            rgb(0xEA580C).into(),
            rgb(0xDB2777).into(),
        ] {
            for dark in [false, true] {
                let resolved = resolve_primary_palette(seed, dark);
                assert_eq!(resolved.foreground, white_ink());
                assert!(contrast_ratio(luminance(resolved.primary), 1.0) >= 4.5);
            }
        }
        for bright in [rgb(0xFACC15).into(), rgb(0xA3E635).into()] {
            for dark in [false, true] {
                let resolved = resolve_primary_palette(bright, dark);
                assert_eq!(resolved.foreground, dark_ink());
                assert!(contrast_ratio(luminance(resolved.primary), luminance(dark_ink())) >= 4.5);
            }
        }
    }
}
