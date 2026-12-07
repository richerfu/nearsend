//! Responsive layout selection for phone, tablet, and 2-in-1 windows.

use crate::platform::device::{current_device_class, DeviceClass};
use crate::ui::theme::sizing;
use crate::GlobalOpenHarmonyApp;
use gpui::{px, App, Pixels, Window};
use std::sync::atomic::{AtomicU8, Ordering};

const TABLET_SIDEBAR_BREAKPOINT: f32 = 720.0;
const DESKTOP_SIDEBAR_BREAKPOINT: f32 = 720.0;
const OTHER_SIDEBAR_BREAKPOINT: f32 = 760.0;
const TABLET_TWO_COLUMN_CONTENT_MIN: f32 = 704.0;
const DESKTOP_TWO_COLUMN_CONTENT_MIN: f32 = 700.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutMode {
    Phone,
    Tablet,
    Desktop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LayoutPreference {
    #[default]
    Auto,
    Phone,
    Tablet,
    Desktop,
}

impl LayoutPreference {
    pub const OPTIONS: &'static [&'static str] = &["自动", "手机", "平板", "电脑"];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "自动",
            Self::Phone => "手机",
            Self::Tablet => "平板",
            Self::Desktop => "电脑",
        }
    }

    pub fn from_label(label: &str) -> Self {
        match label {
            "手机" => Self::Phone,
            "平板" => Self::Tablet,
            "电脑" => Self::Desktop,
            _ => Self::Auto,
        }
    }

    fn to_u8(self) -> u8 {
        match self {
            Self::Auto => 0,
            Self::Phone => 1,
            Self::Tablet => 2,
            Self::Desktop => 3,
        }
    }

    fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::Phone,
            2 => Self::Tablet,
            3 => Self::Desktop,
            _ => Self::Auto,
        }
    }
}

static LAYOUT_PREFERENCE: AtomicU8 = AtomicU8::new(0);

pub fn current_layout_preference() -> LayoutPreference {
    LayoutPreference::from_u8(LAYOUT_PREFERENCE.load(Ordering::Relaxed))
}

pub fn set_layout_preference(preference: LayoutPreference) {
    LAYOUT_PREFERENCE.store(preference.to_u8(), Ordering::Relaxed);
}

/// Directory picking is gated by device capability, and also hidden when
/// explicitly previewing the Phone form factor on a desktop/tablet host.
pub fn show_directory_picker_ui() -> bool {
    if current_layout_preference() == LayoutPreference::Phone {
        return false;
    }
    crate::platform::file_picker::is_directory_picker_supported()
}

#[derive(Clone, Copy, Debug)]
pub struct ResponsiveLayout {
    pub mode: LayoutMode,
    pub viewport_width: Pixels,
    pub content_width: Pixels,
    pub page_padding: Pixels,
    pub two_column: bool,
    pub sidebar_collapsed: bool,
}

impl ResponsiveLayout {
    pub fn current(window: &Window, cx: &App) -> Self {
        Self::current_with_sidebar(window, false, cx)
    }

    pub fn current_with_sidebar(window: &Window, sidebar_collapsed: bool, cx: &App) -> Self {
        let width = f32::from(window.viewport_size().width);
        let has_pointer = cx
            .try_global::<GlobalOpenHarmonyApp>()
            .map(|app| app.0.config().has_pointer_device)
            .unwrap_or(false);
        let device_class = current_device_class();
        let preference = current_layout_preference();
        Self::from_metrics_with_options(
            width,
            has_pointer,
            device_class,
            preference,
            sidebar_collapsed,
        )
    }

    #[cfg(test)]
    pub(crate) fn from_metrics(width: f32, has_pointer: bool, device_class: DeviceClass) -> Self {
        Self::from_metrics_with_options(
            width,
            has_pointer,
            device_class,
            LayoutPreference::Auto,
            false,
        )
    }

    pub(crate) fn from_metrics_with_options(
        width: f32,
        has_pointer: bool,
        device_class: DeviceClass,
        preference: LayoutPreference,
        sidebar_collapsed: bool,
    ) -> Self {
        let mode = match preference {
            LayoutPreference::Auto => classify_layout(width, has_pointer, device_class),
            LayoutPreference::Phone => LayoutMode::Phone,
            LayoutPreference::Tablet => LayoutMode::Tablet,
            LayoutPreference::Desktop => LayoutMode::Desktop,
        };
        let sidebar_px = match (mode, sidebar_collapsed) {
            (LayoutMode::Phone, _) => 0.0,
            (LayoutMode::Tablet, false) => f32::from(sizing::SIDEBAR_WIDTH),
            (LayoutMode::Tablet, true) => f32::from(sizing::SIDEBAR_COLLAPSED_WIDTH),
            (LayoutMode::Desktop, false) => f32::from(sizing::SIDEBAR_WIDTH_DESKTOP),
            (LayoutMode::Desktop, true) => f32::from(sizing::SIDEBAR_COLLAPSED_WIDTH_DESKTOP),
        };
        let content_area_width = (width - sidebar_px).max(0.0);
        let two_column = match mode {
            LayoutMode::Phone => false,
            LayoutMode::Tablet => content_area_width >= TABLET_TWO_COLUMN_CONTENT_MIN,
            LayoutMode::Desktop => content_area_width >= DESKTOP_TWO_COLUMN_CONTENT_MIN,
        };

        match mode {
            LayoutMode::Phone => Self {
                mode,
                viewport_width: px(width),
                content_width: px(640.),
                page_padding: px(16.),
                two_column,
                sidebar_collapsed: false,
            },
            LayoutMode::Tablet => Self {
                mode,
                viewport_width: px(width),
                content_width: px(1120.),
                page_padding: px(24.),
                two_column,
                sidebar_collapsed,
            },
            LayoutMode::Desktop => Self {
                mode,
                viewport_width: px(width),
                content_width: px(1180.),
                page_padding: px(24.),
                two_column,
                sidebar_collapsed,
            },
        }
    }

    /// True on wide layouts (Tablet and 2-in-1/PC) that display the left sidebar.
    pub fn is_desktop(self) -> bool {
        matches!(self.mode, LayoutMode::Tablet | LayoutMode::Desktop)
    }

    /// True specifically on pointer-first 2-in-1/PC windows.
    pub fn is_pointer_desktop(self) -> bool {
        self.mode == LayoutMode::Desktop
    }

    /// True when the viewport is wide enough to split workspace cards into two columns.
    pub fn is_two_column(self) -> bool {
        self.two_column
    }

    pub fn sidebar_width(self) -> Pixels {
        match (self.mode, self.sidebar_collapsed) {
            (LayoutMode::Desktop, false) => sizing::SIDEBAR_WIDTH_DESKTOP,
            (LayoutMode::Desktop, true) => sizing::SIDEBAR_COLLAPSED_WIDTH_DESKTOP,
            (LayoutMode::Tablet | LayoutMode::Phone, false) => sizing::SIDEBAR_WIDTH,
            (LayoutMode::Tablet | LayoutMode::Phone, true) => sizing::SIDEBAR_COLLAPSED_WIDTH,
        }
    }

    pub fn header_height(self) -> Pixels {
        match self.mode {
            LayoutMode::Desktop => px(48.),
            LayoutMode::Tablet | LayoutMode::Phone => px(52.),
        }
    }

    pub fn card_radius(self) -> Pixels {
        match self.mode {
            LayoutMode::Desktop => px(12.),
            LayoutMode::Tablet | LayoutMode::Phone => px(16.),
        }
    }

    pub fn content_max_width(self, wide_width: f32) -> Pixels {
        match self.mode {
            LayoutMode::Phone => self.content_width,
            LayoutMode::Tablet | LayoutMode::Desktop => px(wide_width),
        }
    }

    /// Clamps a preferred dialog width so narrow mobile screens keep side margins.
    pub fn dialog_width(self, preferred: f32) -> Pixels {
        let viewport = f32::from(self.viewport_width);
        let target = if self.is_desktop() {
            preferred.max(360.0)
        } else {
            preferred
        };
        if viewport > 0.0 {
            px((viewport - 32.0).max(260.0).min(target))
        } else {
            px(target)
        }
    }
}

fn classify_layout(width: f32, has_pointer: bool, device_class: DeviceClass) -> LayoutMode {
    match device_class {
        DeviceClass::Phone => LayoutMode::Phone,
        DeviceClass::TwoInOne => {
            if width >= DESKTOP_SIDEBAR_BREAKPOINT {
                LayoutMode::Desktop
            } else {
                LayoutMode::Phone
            }
        }
        DeviceClass::Tablet => {
            if width >= TABLET_SIDEBAR_BREAKPOINT {
                LayoutMode::Tablet
            } else {
                LayoutMode::Phone
            }
        }
        DeviceClass::Other => {
            if has_pointer && width >= DESKTOP_SIDEBAR_BREAKPOINT {
                LayoutMode::Desktop
            } else if width >= OTHER_SIDEBAR_BREAKPOINT {
                LayoutMode::Tablet
            } else {
                LayoutMode::Phone
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_layout_stays_compact() {
        assert_eq!(
            classify_layout(430.0, false, DeviceClass::Phone),
            LayoutMode::Phone
        );
        assert_eq!(
            classify_layout(1200.0, true, DeviceClass::Phone),
            LayoutMode::Phone
        );
        assert_eq!(
            classify_layout(719.0, true, DeviceClass::TwoInOne),
            LayoutMode::Phone
        );
        assert_eq!(
            classify_layout(719.0, false, DeviceClass::Tablet),
            LayoutMode::Phone
        );
    }

    #[test]
    fn tablet_and_desktop_windows_use_distinct_wide_modes() {
        assert_eq!(
            classify_layout(720.0, false, DeviceClass::Tablet),
            LayoutMode::Tablet
        );
        assert_eq!(
            classify_layout(1180.0, false, DeviceClass::Tablet),
            LayoutMode::Tablet
        );
        assert_eq!(
            classify_layout(720.0, false, DeviceClass::TwoInOne),
            LayoutMode::Desktop
        );
        assert_eq!(
            classify_layout(1280.0, true, DeviceClass::TwoInOne),
            LayoutMode::Desktop
        );
        assert_eq!(
            classify_layout(840.0, true, DeviceClass::Other),
            LayoutMode::Desktop
        );
        assert_eq!(
            classify_layout(840.0, false, DeviceClass::Other),
            LayoutMode::Tablet
        );
    }

    #[test]
    fn two_column_layout_activates_only_on_spacious_wide_viewports() {
        let narrow_tablet = ResponsiveLayout::from_metrics(800.0, false, DeviceClass::Tablet);
        assert!(narrow_tablet.is_desktop());
        assert!(!narrow_tablet.is_two_column());

        let landscape_tablet = ResponsiveLayout::from_metrics(1180.0, false, DeviceClass::Tablet);
        assert!(landscape_tablet.is_desktop());
        assert!(!landscape_tablet.is_pointer_desktop());
        assert!(landscape_tablet.is_two_column());

        let min_pc = ResponsiveLayout::from_metrics(720.0, true, DeviceClass::TwoInOne);
        assert!(min_pc.is_desktop());
        assert!(min_pc.is_pointer_desktop());
        assert!(!min_pc.is_two_column());

        let wide_pc = ResponsiveLayout::from_metrics(1280.0, true, DeviceClass::TwoInOne);
        assert!(wide_pc.is_pointer_desktop());
        assert!(wide_pc.is_two_column());
    }

    #[test]
    fn content_and_dialog_widths_adapt_to_viewport() {
        let phone = ResponsiveLayout::from_metrics(360.0, false, DeviceClass::Phone);
        let desktop = ResponsiveLayout::from_metrics(1280.0, true, DeviceClass::TwoInOne);

        assert_eq!(phone.content_max_width(800.0), px(640.));
        assert_eq!(desktop.content_max_width(800.0), px(800.));
        assert_eq!(phone.dialog_width(380.0), px(328.));
        assert_eq!(desktop.dialog_width(380.0), px(380.));
    }

    #[test]
    fn collapsing_sidebar_frees_width_for_two_column_and_override_switches_modes() {
        let expanded_mid = ResponsiveLayout::from_metrics_with_options(
            820.0,
            true,
            DeviceClass::TwoInOne,
            LayoutPreference::Auto,
            false,
        );
        assert!(!expanded_mid.is_two_column());
        assert_eq!(expanded_mid.sidebar_width(), sizing::SIDEBAR_WIDTH_DESKTOP);

        let collapsed_mid = ResponsiveLayout::from_metrics_with_options(
            820.0,
            true,
            DeviceClass::TwoInOne,
            LayoutPreference::Auto,
            true,
        );
        assert!(collapsed_mid.is_two_column());
        assert_eq!(
            collapsed_mid.sidebar_width(),
            sizing::SIDEBAR_COLLAPSED_WIDTH_DESKTOP
        );

        let forced_phone = ResponsiveLayout::from_metrics_with_options(
            1280.0,
            true,
            DeviceClass::TwoInOne,
            LayoutPreference::Phone,
            false,
        );
        assert_eq!(forced_phone.mode, LayoutMode::Phone);
        assert!(!forced_phone.is_desktop());

        let forced_tablet = ResponsiveLayout::from_metrics_with_options(
            1280.0,
            true,
            DeviceClass::TwoInOne,
            LayoutPreference::Tablet,
            false,
        );
        assert_eq!(forced_tablet.mode, LayoutMode::Tablet);
        assert!(forced_tablet.is_desktop());
        assert!(!forced_tablet.is_pointer_desktop());
    }
}
