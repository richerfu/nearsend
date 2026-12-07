//! HarmonyOS visual avoid-area insets for the shared GPUI page root.

use crate::platform::device::{current_device_class, DeviceClass};
use crate::GlobalOpenHarmonyApp;
use gpui::{px, App, Pixels};
use openharmony_ability::AvoidAreaType;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeAreaInsets {
    pub top: Pixels,
    pub right: Pixels,
    pub bottom: Pixels,
    pub left: Pixels,
}

/// Insets that keep every routed page clear of system bars and display cutouts.
///
/// The entry window normally uses fullscreen layout. The content-rect delta is
/// still subtracted defensively so a platform fallback to non-fullscreen layout
/// cannot apply the same safe area twice.
pub fn current(cx: &App) -> SafeAreaInsets {
    let device_class = current_device_class();
    let Some(app) = cx.try_global::<GlobalOpenHarmonyApp>() else {
        return fallback(device_class);
    };
    let ohos = &app.0;
    let scale = normalized_scale(ohos.scale());
    let content = ohos.content_rect();
    let window = ohos.window_rect_for(0);

    let mut top_px = 0.0_f32;
    let mut right_px = 0.0_f32;
    let mut bottom_px = 0.0_f32;
    let mut left_px = 0.0_f32;

    for area_type in [
        AvoidAreaType::System,
        AvoidAreaType::Cutout,
        AvoidAreaType::NavigationIndicator,
    ] {
        let Some(area) = ohos.avoid_area(area_type) else {
            continue;
        };
        if !area.visible {
            continue;
        }
        top_px = top_px.max(area.top_rect.height.max(0) as f32);
        right_px = right_px.max(area.right_rect.width.max(0) as f32);
        bottom_px = bottom_px.max(area.bottom_rect.height.max(0) as f32);
        left_px = left_px.max(area.left_rect.width.max(0) as f32);
    }

    let applied_top = content.top.max(0) as f32;
    let applied_left = content.left.max(0) as f32;
    let applied_right = (window.width - content.width - content.left).max(0) as f32;
    let applied_bottom = (window.height - content.height - content.top).max(0) as f32;

    let extra_top = ((top_px - applied_top) / scale).max(0.0);
    let extra_right = ((right_px - applied_right) / scale).max(0.0);
    let extra_bottom = ((bottom_px - applied_bottom) / scale).max(0.0);
    let extra_left = ((left_px - applied_left) / scale).max(0.0);

    apply_minimum_insets(
        device_class,
        extra_top,
        extra_right,
        extra_bottom,
        extra_left,
    )
}

fn apply_minimum_insets(
    device_class: DeviceClass,
    extra_top: f32,
    extra_right: f32,
    extra_bottom: f32,
    extra_left: f32,
) -> SafeAreaInsets {
    match device_class {
        // Desktop 2-in-1 windows already expose exact window-decor avoid areas;
        // do not inject artificial mobile status-bar padding when none is needed.
        DeviceClass::TwoInOne => SafeAreaInsets {
            top: px(extra_top),
            right: px(extra_right),
            bottom: px(extra_bottom),
            left: px(extra_left),
        },
        DeviceClass::Phone | DeviceClass::Tablet | DeviceClass::Other => SafeAreaInsets {
            top: px(extra_top.max(8.0)),
            right: px(extra_right),
            bottom: px(extra_bottom.max(4.0)),
            left: px(extra_left),
        },
    }
}

fn fallback(device_class: DeviceClass) -> SafeAreaInsets {
    match device_class {
        DeviceClass::TwoInOne => SafeAreaInsets::default(),
        DeviceClass::Phone | DeviceClass::Tablet | DeviceClass::Other => SafeAreaInsets {
            top: px(12.),
            right: px(0.),
            bottom: px(8.),
            left: px(0.),
        },
    }
}

fn normalized_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_does_not_force_mobile_bar_gaps() {
        assert_eq!(
            apply_minimum_insets(DeviceClass::TwoInOne, 0.0, 0.0, 0.0, 0.0),
            SafeAreaInsets::default()
        );
        assert_eq!(
            apply_minimum_insets(DeviceClass::TwoInOne, 36.0, 0.0, 0.0, 0.0),
            SafeAreaInsets {
                top: px(36.),
                right: px(0.),
                bottom: px(0.),
                left: px(0.),
            }
        );
    }

    #[test]
    fn phone_and_tablet_keep_defensive_minimum_gaps() {
        let insets = apply_minimum_insets(DeviceClass::Phone, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(insets.top, px(8.));
        assert_eq!(insets.bottom, px(4.));
    }
}
