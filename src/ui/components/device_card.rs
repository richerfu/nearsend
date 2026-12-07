use crate::ui::components::{device_badge::DeviceBadge, progress_bar::ProgressBar};
use crate::ui::icons::{app_icon, paths};
use crate::ui::responsive::ResponsiveLayout;
use crate::ui::theme::{radius, sizing, spacing};
use gpui::{div, prelude::*, px, Window};
use gpui_component::{
    button::{Button, ButtonVariants as _},
    h_flex, v_flex, ActiveTheme as _, Size, StyledExt as _,
};
use localsend::http::state::ClientInfo;
use localsend::model::discovery::DeviceType;

/// Device card matching LocalSend's DeviceListTile, styled as a shadcn card.
#[derive(IntoElement)]
pub struct DeviceCard {
    device: ClientInfo,
    is_favorite: bool,
    protocol_badge: Option<String>,
    ip_suffix_badge: Option<String>,
    name_override: Option<String>,
    info: Option<String>,
    progress: Option<f64>,
    on_select: Option<std::rc::Rc<dyn Fn(&ClientInfo, &mut Window, &mut gpui::App) + 'static>>,
    on_favorite_tap:
        Option<std::rc::Rc<dyn Fn(&ClientInfo, &mut Window, &mut gpui::App) + 'static>>,
}

impl DeviceCard {
    pub fn new(device: ClientInfo) -> Self {
        Self {
            device,
            is_favorite: false,
            protocol_badge: None,
            ip_suffix_badge: None,
            name_override: None,
            info: None,
            progress: None,
            on_select: None,
            on_favorite_tap: None,
        }
    }

    pub fn is_favorite(mut self, is_favorite: bool) -> Self {
        self.is_favorite = is_favorite;
        self
    }

    pub fn protocol_badge(mut self, label: impl Into<String>) -> Self {
        self.protocol_badge = Some(label.into());
        self
    }

    pub fn ip_suffix_badge(mut self, label: impl Into<String>) -> Self {
        self.ip_suffix_badge = Some(label.into());
        self
    }

    pub fn name_override(mut self, name: impl Into<String>) -> Self {
        self.name_override = Some(name.into());
        self
    }

    #[allow(dead_code)]
    pub fn info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }

    #[allow(dead_code)]
    pub fn progress(mut self, progress: Option<f64>) -> Self {
        self.progress = progress;
        self
    }

    #[allow(dead_code)]
    pub fn on_select<F>(mut self, handler: F) -> Self
    where
        F: Fn(&ClientInfo, &mut Window, &mut gpui::App) + 'static,
    {
        self.on_select = Some(std::rc::Rc::new(handler));
        self
    }

    pub fn on_favorite_tap<F>(mut self, handler: F) -> Self
    where
        F: Fn(&ClientInfo, &mut Window, &mut gpui::App) + 'static,
    {
        self.on_favorite_tap = Some(std::rc::Rc::new(handler));
        self
    }
}

fn device_type_icon_path(device_type: &Option<DeviceType>) -> &'static str {
    match device_type {
        Some(DeviceType::Mobile) => paths::SMARTPHONE,
        Some(DeviceType::Desktop) => paths::MONITOR,
        Some(DeviceType::Web) => paths::GLOBE,
        Some(DeviceType::Server) | Some(DeviceType::Headless) => paths::SERVER,
        None => paths::SMARTPHONE,
    }
}

impl gpui::RenderOnce for DeviceCard {
    fn render(self, window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let layout = ResponsiveLayout::current(window, cx);
        let is_pc = layout.is_pointer_desktop();
        let device = self.device.clone();
        let on_select = self.on_select.clone();
        let on_favorite_tap = self.on_favorite_tap.clone();
        let device_name = self.name_override.unwrap_or_else(|| device.alias.clone());
        let is_favorite = self.is_favorite;
        let protocol_badge = self
            .protocol_badge
            .clone()
            .unwrap_or_else(|| "LAN • HTTP".to_string());
        let ip_suffix_badge = self.ip_suffix_badge.clone();
        let info = self.info.clone();
        let progress = self.progress;
        let icon_path = device_type_icon_path(&device.device_type);
        let hover_bg = cx.theme().muted.opacity(0.45);
        let hover_border = cx.theme().primary.opacity(0.45);

        let subtitle = if let Some(ref info_text) = info {
            div()
                .w_full()
                .overflow_hidden()
                .truncate()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(info_text.clone())
                .into_any_element()
        } else if let Some(progress_val) = progress {
            ProgressBar::new(
                format!("device-progress-{}", device.alias),
                Some(progress_val),
            )
            .into_any_element()
        } else {
            h_flex()
                .gap(px(6.))
                .flex_wrap()
                .items_center()
                .child(DeviceBadge::new(protocol_badge).colors(
                    cx.theme().primary.opacity(0.14),
                    cx.theme().primary,
                    cx.theme().primary.opacity(0.28),
                ))
                .when_some(ip_suffix_badge, |this, tag| {
                    this.child(DeviceBadge::new(tag))
                })
                .when_some(device.device_model.clone(), |this, model| {
                    this.child(DeviceBadge::new(model))
                })
                .into_any_element()
        };

        let icon_box = if is_pc { px(38.) } else { px(42.) };
        let card_padding = if is_pc { px(12.) } else { sizing::CARD_PADDING };

        div()
            .w_full()
            .bg(cx.theme().background)
            .border_1()
            .border_color(cx.theme().border.opacity(0.82))
            .rounded(layout.card_radius())
            .p(card_padding)
            .cursor_pointer()
            .hover(move |style| style.bg(hover_bg).border_color(hover_border))
            .child(
                h_flex()
                    .items_center()
                    .gap(if is_pc { px(12.) } else { spacing::MD })
                    .w_full()
                    .child(
                        div()
                            .w(icon_box)
                            .h(icon_box)
                            .rounded(if is_pc { radius::SM } else { radius::MD })
                            .bg(cx.theme().muted)
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .child(app_icon(icon_path, Size::Small, cx.theme().foreground)),
                    )
                    .child(
                        v_flex()
                            .gap(px(5.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .w_full()
                                    .overflow_hidden()
                                    .truncate()
                                    .text_base()
                                    .font_semibold()
                                    .text_color(cx.theme().foreground)
                                    .child(device_name),
                            )
                            .child(subtitle),
                    )
                    .child(if on_favorite_tap.is_some() || on_select.is_some() {
                        Button::new(format!("favorite-{}", device.token))
                            .ghost()
                            .h(if is_pc { px(36.) } else { sizing::ICON_BUTTON })
                            .w(if is_pc { px(36.) } else { sizing::ICON_BUTTON })
                            .p(px(0.))
                            .rounded_full()
                            .on_click(move |_event, window, cx| {
                                if let Some(ref handler) = on_favorite_tap {
                                    handler(&device, window, cx);
                                } else if let Some(ref handler) = on_select {
                                    handler(&device, window, cx);
                                }
                            })
                            .child(app_icon(
                                paths::HEART,
                                Size::Small,
                                if is_favorite {
                                    cx.theme().danger
                                } else {
                                    cx.theme().muted_foreground
                                },
                            ))
                            .into_any_element()
                    } else {
                        Button::new(format!("send-{}", device.token))
                            .primary()
                            .on_click(move |_event, window, cx| {
                                if let Some(ref handler) = on_select {
                                    handler(&device, window, cx);
                                }
                            })
                            .child("发送")
                            .into_any_element()
                    }),
            )
    }
}
