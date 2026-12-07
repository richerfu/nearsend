//! Receive tab content for home page across phone, tablet, and 2-in-1 windows.

use super::HomePage;
use super::QuickSaveMode;
use crate::ui::components::chrome::{
    circle_icon_button, dialog_title, page_canvas_bg, surface_card_for, tab_header,
    toolbar_pill_button, CircleIconTrigger,
};
use crate::ui::components::logo::Logo;
use crate::ui::icons::paths;
use crate::ui::responsive::ResponsiveLayout;
use crate::ui::routes;
use crate::ui::theme::{radius, spacing};
use gpui::{div, prelude::*, px, Anchor, AnyElement, Context, Window};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{
    button::{Button, ButtonVariant, ButtonVariants as _},
    dialog::{DialogAction, DialogButtonProps, DialogFooter},
    h_flex,
    popover::Popover,
    v_flex, ActiveTheme as _, StyledExt as _, WindowExt as _,
};

pub fn render_receive_content(
    home: &mut HomePage,
    window: &mut Window,
    cx: &mut Context<HomePage>,
) -> AnyElement {
    let layout = ResponsiveLayout::current_with_sidebar(window, home.sidebar_collapsed, cx);
    let desktop = layout.is_desktop();
    let two_column = layout.is_two_column();
    let show_advanced = home.receive_state.show_advanced;
    let quick_save_mode = home.receive_state.quick_save_mode;
    let server_alias = home.receive_state.server_alias.clone();
    let server_ips = home.receive_state.server_ips.clone();
    let server_port = home.receive_state.server_port;
    let server_running = home.receive_state.server_running;
    let encryption = home.settings_state.encryption;
    let destination = home.settings_state.destination.clone();
    let animations = home.settings_state.animations;
    let home_entity = cx.entity();
    let quick_save_selected_index = match quick_save_mode {
        QuickSaveMode::Off => 0,
        QuickSaveMode::Favorites => 1,
        QuickSaveMode::On => 2,
    };
    let quick_save_mode_tag = match quick_save_mode {
        QuickSaveMode::Off => "手动确认",
        QuickSaveMode::Favorites => "仅收藏夹",
        QuickSaveMode::On => "自动接收",
    };
    let quick_save_description = match quick_save_mode {
        QuickSaveMode::Off => "收到传输请求时先弹窗确认，适合公共网络。",
        QuickSaveMode::Favorites => "自动接收收藏夹中可信设备发送的内容。",
        QuickSaveMode::On => "自动接收当前局域网内的所有文件传输请求。",
    };

    let status_color = if server_running {
        cx.theme().primary
    } else {
        cx.theme().muted_foreground
    };
    let status_badge = h_flex()
        .items_center()
        .gap(px(6.))
        .px(px(9.))
        .py(px(3.))
        .rounded(radius::FULL)
        .bg(if server_running {
            cx.theme().primary.opacity(0.12)
        } else {
            cx.theme().muted
        })
        .child(div().w(px(7.)).h(px(7.)).rounded_full().bg(status_color))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(if server_running {
                    cx.theme().primary
                } else {
                    cx.theme().muted_foreground
                })
                .child(if server_running {
                    "正在接收"
                } else {
                    "服务已暂停"
                }),
        )
        .into_any_element();

    let actions = render_receive_actions(
        home_entity.clone(),
        layout,
        show_advanced,
        server_alias.clone(),
        server_ips.clone(),
        server_port.to_string(),
        cx,
    );
    let quick_save_control =
        render_quick_save_control(home_entity, layout, quick_save_selected_index, cx);
    let visual_id = if server_running && !server_ips.is_empty() {
        format_visual_ip_ids(&server_ips)
    } else {
        "离线".to_string()
    };
    let primary_endpoint = if server_running {
        server_ips
            .first()
            .map(|ip| format!("{ip}:{server_port}"))
            .unwrap_or_else(|| format!("端口 {server_port}"))
    } else {
        "未监听".to_string()
    };

    let hero_card = surface_card_for(layout, cx)
        .when(two_column, |this| {
            this.flex_1().flex().flex_col().justify_center()
        })
        .p(if two_column { px(30.) } else { px(24.) })
        .child(
            v_flex()
                .w_full()
                .items_center()
                .justify_center()
                .gap(px(12.))
                .child(
                    div()
                        .w(if two_column { px(152.) } else { px(144.) })
                        .h(if two_column { px(152.) } else { px(144.) })
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Logo::default()
                                .size(if two_column { 152. } else { 144. })
                                .spinning(server_running && animations)
                                .duration(15),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .max_w(px(520.))
                        .overflow_hidden()
                        .truncate()
                        .text_color(cx.theme().foreground)
                        .font_bold()
                        .text_center()
                        .when(two_column, |this| this.text_3xl())
                        .when(!two_column, |this| this.text_2xl())
                        .child(server_alias.clone()),
                )
                .child(
                    h_flex()
                        .items_center()
                        .justify_center()
                        .flex_wrap()
                        .gap(px(8.))
                        .child(
                            div()
                                .rounded_full()
                                .bg(if server_running {
                                    cx.theme().primary.opacity(0.14)
                                } else {
                                    cx.theme().muted
                                })
                                .px(px(12.))
                                .py(px(4.))
                                .text_sm()
                                .font_semibold()
                                .text_color(if server_running {
                                    cx.theme().primary
                                } else {
                                    cx.theme().muted_foreground
                                })
                                .child(visual_id),
                        )
                        .when(!two_column && server_running, |this| {
                            this.child(
                                div()
                                    .rounded_full()
                                    .bg(cx.theme().muted)
                                    .px(px(10.))
                                    .py(px(4.))
                                    .text_xs()
                                    .font_medium()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(primary_endpoint.clone()),
                            )
                        }),
                )
                .child(
                    div()
                        .max_w(px(360.))
                        .text_xs()
                        .line_height(px(18.))
                        .text_center()
                        .text_color(cx.theme().muted_foreground)
                        .child(if server_running {
                            "同一局域网下的设备可发现并向本机发送文件或文本"
                        } else {
                            "接收服务当前已暂停，可在设置中重新启动"
                        }),
                ),
        );

    let quick_save_card = surface_card_for(layout, cx)
        .p(if desktop { px(18.) } else { px(16.) })
        .child(
            v_flex()
                .w_full()
                .gap(px(12.))
                .child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child("自动保存"),
                        )
                        .child(
                            div()
                                .px(px(8.))
                                .py(px(2.))
                                .rounded(radius::FULL)
                                .bg(cx.theme().muted)
                                .text_xs()
                                .font_medium()
                                .text_color(cx.theme().muted_foreground)
                                .child(quick_save_mode_tag),
                        ),
                )
                .child(quick_save_control)
                .child(
                    div()
                        .text_xs()
                        .line_height(px(18.))
                        .text_color(cx.theme().muted_foreground)
                        .child(quick_save_description),
                ),
        );

    let service_info_card = {
        let ip_display = if server_ips.is_empty() {
            "未检测到局域网 IP".to_string()
        } else {
            server_ips.join(" · ")
        };
        let save_dir_display = destination
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .unwrap_or("接收时选择位置")
            .to_string();

        surface_card_for(layout, cx).p(px(18.)).child(
            v_flex()
                .w_full()
                .gap(px(10.))
                .child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child("本机服务信息"),
                        )
                        .child(
                            div()
                                .px(px(8.))
                                .py(px(2.))
                                .rounded(radius::FULL)
                                .bg(if encryption {
                                    cx.theme().primary.opacity(0.14)
                                } else {
                                    cx.theme().muted
                                })
                                .text_xs()
                                .font_medium()
                                .text_color(if encryption {
                                    cx.theme().primary
                                } else {
                                    cx.theme().muted_foreground
                                })
                                .child(if encryption { "HTTPS" } else { "HTTP" }),
                        ),
                )
                .child(
                    v_flex()
                        .w_full()
                        .child(render_service_detail_row(
                            "设备别名",
                            &server_alias,
                            false,
                            cx,
                        ))
                        .child(render_service_detail_row("本机 IP", &ip_display, false, cx))
                        .child(render_service_detail_row(
                            "监听端口",
                            &server_port.to_string(),
                            false,
                            cx,
                        ))
                        .child(render_service_detail_row(
                            "保存目录",
                            &save_dir_display,
                            true,
                            cx,
                        )),
                ),
        )
    };

    let body = if two_column {
        let right_col_width = if layout.is_pointer_desktop() {
            px(380.)
        } else {
            px(360.)
        };
        h_flex()
            .w_full()
            .max_w(px(1040.))
            .mx_auto()
            .p(layout.page_padding)
            .items_stretch()
            .gap(px(20.))
            .child(v_flex().flex_1().min_w(px(0.)).child(hero_card))
            .child(
                v_flex()
                    .w(right_col_width)
                    .flex_none()
                    .gap(px(16.))
                    .child(quick_save_card)
                    .child(service_info_card),
            )
            .into_any_element()
    } else {
        v_flex()
            .w_full()
            .max_w(px(580.))
            .mx_auto()
            .p(layout.page_padding)
            .gap(px(16.))
            .child(hero_card)
            .child(quick_save_card)
            .when(desktop, |this| this.child(service_info_card))
            .into_any_element()
    };

    v_flex()
        .size_full()
        .bg(page_canvas_bg(cx))
        .child(tab_header("接收", Some(status_badge), actions, layout, cx))
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .overflow_y_scrollbar()
                .child(body),
        )
        .into_any_element()
}

fn render_service_detail_row(
    label: &str,
    value: &str,
    last: bool,
    cx: &gpui::App,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .py(px(8.))
        .when(!last, |this| {
            this.border_b_1()
                .border_color(cx.theme().border.opacity(0.65))
        })
        .child(
            div()
                .flex_none()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .truncate()
                .text_right()
                .text_xs()
                .font_medium()
                .text_color(cx.theme().foreground)
                .child(value.to_string()),
        )
}

fn render_receive_actions(
    home_entity: gpui::Entity<HomePage>,
    layout: ResponsiveLayout,
    show_advanced: bool,
    info_alias: String,
    info_ips: Vec<String>,
    server_port: String,
    cx: &mut Context<HomePage>,
) -> AnyElement {
    let history_btn = if layout.is_desktop() {
        toolbar_pill_button(
            "receive-history",
            paths::HISTORY,
            "历史记录",
            layout,
            cx,
            |this, _event, window, cx| {
                this.navigate_to(routes::RECEIVE_HISTORY, cx);
                window.refresh();
            },
        )
        .into_any_element()
    } else {
        circle_icon_button(
            "receive-history",
            paths::HISTORY,
            cx,
            |this, _event, window, cx| {
                this.navigate_to(routes::RECEIVE_HISTORY, cx);
                window.refresh();
            },
        )
        .into_any_element()
    };

    h_flex()
        .items_center()
        .gap(spacing::SM)
        .child(history_btn)
        .child(
            div().flex_none().child(
                Popover::new("receive-info")
                    .anchor(Anchor::TopRight)
                    .overlay_closable(false)
                    .open(show_advanced)
                    .on_open_change({
                        let home_entity = home_entity.clone();
                        move |open, _window, cx| {
                            home_entity.update(cx, |this, cx| {
                                this.receive_state.show_advanced = *open;
                                cx.notify();
                            });
                        }
                    })
                    .trigger(
                        CircleIconTrigger::from_path("receive-info-trigger", paths::INFO, cx)
                            .on_click(cx.listener(|this, _event, _window, cx| {
                                this.receive_state.show_advanced =
                                    !this.receive_state.show_advanced;
                                cx.notify();
                            })),
                    )
                    .content(move |_state, _window, cx| {
                        v_flex()
                            .w(px(236.))
                            .gap(spacing::SM)
                            .child(render_info_row("别名", &info_alias, cx))
                            .child(
                                h_flex()
                                    .items_start()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .w(px(56.))
                                            .flex_none()
                                            .text_sm()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("IP 地址"),
                                    )
                                    .child(if info_ips.is_empty() {
                                        div()
                                            .text_sm()
                                            .text_color(cx.theme().foreground)
                                            .child("未知")
                                    } else {
                                        v_flex()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .gap(px(2.))
                                            .items_start()
                                            .children(info_ips.iter().map(|ip| {
                                                div()
                                                    .w_full()
                                                    .overflow_hidden()
                                                    .truncate()
                                                    .text_sm()
                                                    .text_color(cx.theme().foreground)
                                                    .child(ip.clone())
                                            }))
                                    }),
                            )
                            .child(render_info_row("端口", &server_port, cx))
                    }),
            ),
        )
        .into_any_element()
}

fn render_quick_save_control(
    home_entity: gpui::Entity<HomePage>,
    layout: ResponsiveLayout,
    selected_index: usize,
    cx: &mut Context<HomePage>,
) -> AnyElement {
    let selected_bg = cx.theme().background;
    let track_bg = cx.theme().muted;
    let selected_fg = cx.theme().foreground;
    let idle_fg = cx.theme().muted_foreground;
    let control_height = if layout.is_pointer_desktop() {
        px(36.)
    } else {
        px(42.)
    };

    h_flex()
        .id("receive-quick-save")
        .w_full()
        .h(control_height)
        .rounded(radius::FULL)
        .p(px(3.))
        .bg(track_bg)
        .border_1()
        .border_color(cx.theme().border.opacity(0.65))
        .child(quick_save_chip(
            "quick-save-off",
            "关",
            selected_index == 0,
            selected_bg,
            selected_fg,
            idle_fg,
            {
                let home_entity = home_entity.clone();
                move |_event, _window, cx| {
                    home_entity.update(cx, |this, _cx| {
                        set_quick_save_mode(this, QuickSaveMode::Off);
                    });
                }
            },
        ))
        .child(quick_save_chip(
            "quick-save-favorites",
            "收藏夹",
            selected_index == 1,
            selected_bg,
            selected_fg,
            idle_fg,
            {
                let home_entity = home_entity.clone();
                move |_event, window, cx| {
                    home_entity.update(cx, |this, _cx| {
                        set_quick_save_mode(this, QuickSaveMode::Favorites);
                    });
                    open_quick_save_notice_dialog(QuickSaveMode::Favorites, window, cx);
                }
            },
        ))
        .child(quick_save_chip(
            "quick-save-on",
            "开",
            selected_index == 2,
            selected_bg,
            selected_fg,
            idle_fg,
            {
                let home_entity = home_entity.clone();
                move |_event, window, cx| {
                    home_entity.update(cx, |this, _cx| {
                        set_quick_save_mode(this, QuickSaveMode::On);
                    });
                    open_quick_save_notice_dialog(QuickSaveMode::On, window, cx);
                }
            },
        ))
        .into_any_element()
}

fn format_visual_ip_ids(server_ips: &[String]) -> String {
    let mut ids = Vec::new();
    for ip in server_ips {
        if let Some(id) = ip.split('.').next_back() {
            if !ids.iter().any(|existing| existing == id) {
                ids.push(id.to_string());
            }
        }
    }
    ids.into_iter()
        .map(|id| format!("#{id}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn set_quick_save_mode(home: &mut HomePage, mode: QuickSaveMode) {
    home.receive_state.quick_save_mode = mode;
    match mode {
        QuickSaveMode::Off => {
            home.settings_state.quick_save = false;
            home.settings_state.quick_save_favorites = false;
        }
        QuickSaveMode::Favorites => {
            home.settings_state.quick_save = false;
            home.settings_state.quick_save_favorites = true;
        }
        QuickSaveMode::On => {
            home.settings_state.quick_save = true;
            home.settings_state.quick_save_favorites = false;
        }
    }
    home.persist_settings();
}

fn open_quick_save_notice_dialog(mode: QuickSaveMode, window: &mut Window, cx: &mut gpui::App) {
    let dialog_width = ResponsiveLayout::current(window, cx).dialog_width(380.0);
    let (title, lines) = match mode {
        QuickSaveMode::Favorites => (
            "自动保存来自“收藏夹(白名单)”设备的文件",
            vec![
                "当前会自动接受收藏夹中设备的文件请求。",
                "警告：这目前并非绝对安全，若您收藏夹列表中的设备指纹被黑客窃取，其仍可以向您发送文件。",
                "但是，此选项比“允许任何设备”更安全。",
            ],
        ),
        QuickSaveMode::On => (
            "自动保存",
            vec![
                "自动接受所有文件传输请求。请注意，这会让此网络中的所有人都可以向你发送文件。",
            ],
        ),
        QuickSaveMode::Off => return,
    };

    let title = title.to_string();
    let lines = lines
        .into_iter()
        .map(|line| line.to_string())
        .collect::<Vec<_>>();

    window.open_dialog(cx, move |dialog, _window, _cx| {
        dialog
            .title(dialog_title(title.clone()))
            .overlay(true)
            .w(dialog_width)
            .child(
                v_flex()
                    .w_full()
                    .gap(px(8.))
                    .children(lines.iter().map(|line| {
                        div()
                            .text_sm()
                            .line_height(px(20.))
                            .text_color(_cx.theme().foreground)
                            .child(line.clone())
                    })),
            )
            .button_props(
                DialogButtonProps::default()
                    .ok_text("确定")
                    .ok_variant(ButtonVariant::Danger),
            )
            .footer(build_alert_dialog_footer("quick-save-notice", "确定"))
    });
}

fn build_alert_dialog_footer(id_prefix: &str, ok_text: &str) -> DialogFooter {
    DialogFooter::new().child(
        DialogAction::new().child(
            Button::new(format!("{id_prefix}-ok"))
                .label(ok_text.to_string())
                .with_variant(ButtonVariant::Danger),
        ),
    )
}

/// Render a single info row with fixed-width label.
fn render_info_row(label: &str, value: &str, cx: &gpui::App) -> impl IntoElement {
    h_flex()
        .items_start()
        .gap(px(8.))
        .w_full()
        .child(
            div()
                .w(px(56.))
                .flex_none()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .truncate()
                .text_sm()
                .text_color(cx.theme().foreground)
                .child(value.to_string()),
        )
}

fn quick_save_chip(
    id: &'static str,
    label: &'static str,
    selected: bool,
    selected_bg: gpui::Hsla,
    selected_fg: gpui::Hsla,
    idle_fg: gpui::Hsla,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_1()
        .h_full()
        .rounded(radius::FULL)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .when(selected, |this| {
            this.bg(selected_bg).shadow(vec![gpui_component::box_shadow(
                px(0.),
                px(1.),
                px(3.),
                px(0.),
                gpui::hsla(0.0, 0.0, 0.0, 0.08),
            )])
        })
        .on_click(on_click)
        .child(
            div()
                .text_sm()
                .when(selected, |this| this.font_semibold())
                .text_color(if selected { selected_fg } else { idle_fg })
                .child(label),
        )
}
