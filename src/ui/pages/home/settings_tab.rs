//! Settings tab: general, receive, send, network, other (uses ui/pages state types).

use super::{ColorMode, HomePage, NetworkFilterMode, SendMode, ThemeMode};
use crate::ui::components::chrome::{page_canvas_bg, tab_header};
use crate::ui::components::logo::Logo;
use crate::ui::components::switch::Switch;
use crate::ui::icons::{app_icon, paths};
use crate::ui::responsive::{
    current_layout_preference, set_layout_preference, show_directory_picker_ui, LayoutPreference,
    ResponsiveLayout,
};
use crate::ui::routes;
use crate::ui::theme::spacing;
use gpui::{
    div, percentage, prelude::*, px, Animation, AnimationExt as _, AnyElement, Context,
    Transformation, Window,
};
use gpui_component::{
    h_flex, v_flex, ActiveTheme as _, InteractiveElementExt as _, Sizable as _, Size,
    StyledExt as _,
};
use std::rc::Rc;
use std::time::Duration;

const SEND_MODE_OPTIONS: &[&str] = &["单设备", "多设备", "链接分享"];
const THEME_MODE_OPTIONS: &[&str] = &["跟随系统", "浅色", "深色"];
const COLOR_MODE_OPTIONS: &[&str] = &["NearSend", "LocalSend", "OLED", "自定义"];
const DEVICE_TYPE_OPTIONS: &[&str] = &["Mobile", "Desktop", "Web", "Server", "Headless"];
const DEVICE_MODEL_OPTIONS: &[&str] = &[
    "自动",
    "OpenHarmony",
    "Android",
    "iPhone",
    "iPad",
    "Windows",
    "macOS",
    "Linux",
];
const NETWORK_FILTER_OPTIONS: &[&str] = &["全部", "白名单", "黑名单"];

// ---------------------------------------------------------------------------
// Reusable helpers
// ---------------------------------------------------------------------------

/// Renders a settings section card with a title and a list of child entries.
fn render_settings_section(
    title: &str,
    layout: ResponsiveLayout,
    cx: &mut Context<HomePage>,
    children: Vec<AnyElement>,
) -> AnyElement {
    let mut inner = v_flex().w_full();
    for (index, child) in children.into_iter().enumerate() {
        if index > 0 {
            inner = inner.child(
                div()
                    .h(px(1.))
                    .ml(px(4.))
                    .bg(cx.theme().border.opacity(0.65)),
            );
        }
        inner = inner.child(child);
    }
    v_flex()
        .w_full()
        .gap(px(8.))
        .child(
            div()
                .px(px(4.))
                .text_sm()
                .font_semibold()
                .text_color(cx.theme().muted_foreground)
                .child(title.to_string()),
        )
        .child(
            div()
                .w_full()
                .bg(cx.theme().background)
                .border_1()
                .border_color(cx.theme().border.opacity(0.82))
                .rounded(layout.card_radius())
                .px(px(14.))
                .py(px(4.))
                .child(inner),
        )
        .into_any_element()
}

fn settings_label(label: &str, cx: &mut Context<HomePage>) -> impl IntoElement {
    div()
        .text_sm()
        .text_color(cx.theme().foreground)
        .flex_1()
        .min_w(px(0.))
        .child(label.to_string())
}

fn settings_chevron(cx: &mut Context<HomePage>) -> impl IntoElement {
    app_icon(
        paths::CHEVRON_RIGHT,
        Size::Small,
        cx.theme().muted_foreground,
    )
}

fn settings_row(layout: ResponsiveLayout) -> gpui::Div {
    let min_h = if layout.is_pointer_desktop() {
        px(44.)
    } else {
        px(48.)
    };
    h_flex()
        .w_full()
        .items_center()
        .min_h(min_h)
        .py(px(6.))
        .gap(px(12.))
}

fn device_type_display(value: &str) -> &'static str {
    match value.trim().to_ascii_lowercase().as_str() {
        "mobile" => "Mobile",
        "web" => "Web",
        "server" => "Server",
        "headless" => "Headless",
        _ => "Desktop",
    }
}

fn device_model_display(value: &str) -> &str {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        "自动"
    } else {
        trimmed
    }
}

fn network_filter_mode_label(mode: NetworkFilterMode) -> &'static str {
    match mode {
        NetworkFilterMode::All => "全部",
        NetworkFilterMode::Whitelist => "白名单",
        NetworkFilterMode::Blacklist => "黑名单",
    }
}

/// A row-wide label target beside a gpui-component Switch.
fn render_boolean_entry(
    label: &str,
    value: bool,
    id: &str,
    layout: ResponsiveLayout,
    cx: &mut Context<HomePage>,
    on_toggle: impl Fn(&mut HomePage, &mut Context<HomePage>) + 'static,
) -> AnyElement {
    let home = cx.entity();
    let switch_id = format!("{id}-switch");
    let on_toggle = Rc::new(on_toggle);
    let on_toggle_row = on_toggle.clone();
    let on_toggle_switch = on_toggle;
    let label_min_h = if layout.is_pointer_desktop() {
        px(44.)
    } else {
        px(48.)
    };
    settings_row(layout)
        .id(id.to_string())
        .cursor_pointer()
        .py_0()
        .gap_0()
        .child(
            // Sibling targets keep a switch press from also activating the row.
            div()
                .id(format!("{id}-label"))
                .flex_1()
                .min_w(px(0.))
                .min_h(label_min_h)
                .flex()
                .items_center()
                .py(px(6.))
                .pr(px(12.))
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    on_toggle_row(this, cx);
                    cx.notify();
                }))
                .child(settings_label(label, cx)),
        )
        .child(
            Switch::new(switch_id)
                .checked(value)
                .large()
                .on_change(move |_, _, cx| {
                    home.update(cx, |this, cx| {
                        on_toggle_switch(this, cx);
                        cx.notify();
                    });
                    cx.stop_propagation();
                }),
        )
        .into_any_element()
}

/// Whole-row navigation (label + chevron).
fn render_nav_entry(
    label: &str,
    id: &str,
    layout: ResponsiveLayout,
    cx: &mut Context<HomePage>,
    on_click: impl Fn(&mut HomePage, &mut Window, &mut Context<HomePage>) + 'static,
) -> AnyElement {
    settings_row(layout)
        .id(id.to_string())
        .cursor_pointer()
        .on_click(cx.listener(move |this, _ev, window, cx| {
            on_click(this, window, cx);
        }))
        .child(settings_label(label, cx))
        .child(settings_chevron(cx))
        .into_any_element()
}

/// Whole-row value editor (label + muted value + chevron).
fn render_value_entry(
    label: &str,
    value: &str,
    id: &str,
    layout: ResponsiveLayout,
    cx: &mut Context<HomePage>,
    on_click: impl Fn(&mut HomePage, &mut Window, &mut Context<HomePage>) + 'static,
) -> AnyElement {
    let value_max_w = if layout.is_desktop() {
        px(240.)
    } else {
        px(168.)
    };
    settings_row(layout)
        .id(id.to_string())
        .cursor_pointer()
        .on_click(cx.listener(move |this, _ev, window, cx| {
            on_click(this, window, cx);
        }))
        .child(settings_label(label, cx))
        .child(
            div()
                .max_w(value_max_w)
                .overflow_hidden()
                .truncate()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(value.to_string()),
        )
        .child(settings_chevron(cx))
        .into_any_element()
}

fn render_refresh_icon(spinning: bool, animations: bool, cx: &mut Context<HomePage>) -> AnyElement {
    let refresh_icon = app_icon(paths::REFRESH, Size::Small, cx.theme().foreground);

    if spinning && animations {
        refresh_icon
            .with_animation(
                "settings-server-refresh-spin",
                Animation::new(Duration::from_millis(900)).repeat(),
                |this, delta| this.transform(Transformation::rotate(percentage(delta))),
            )
            .into_any_element()
    } else {
        refresh_icon.into_any_element()
    }
}

// ---------------------------------------------------------------------------
// Main render
// ---------------------------------------------------------------------------

pub fn render_settings_content(
    app: &mut HomePage,
    window: &mut Window,
    cx: &mut Context<HomePage>,
) -> AnyElement {
    let layout = ResponsiveLayout::current_with_sidebar(window, app.sidebar_collapsed, cx);
    let two_column = layout.is_two_column();
    let advanced = app.settings_state.advanced;
    let animations = app.settings_state.animations;
    let server_running = app.settings_state.server_running;
    let server_paused = app.settings_state.server_paused;
    let server_refreshing = app.server_refreshing;
    let server_alias = app.settings_state.server_alias.clone();
    let server_port = app.settings_state.server_port;
    let share_link_auto_accept = app.settings_state.share_via_link_auto_accept;
    let quick_save = app.settings_state.quick_save;
    let quick_save_favorites = app.settings_state.quick_save_favorites;
    let auto_finish = app.settings_state.auto_finish;
    let save_to_history = app.settings_state.save_to_history;
    let supports_save_directory = show_directory_picker_ui();
    let save_directory = app
        .settings_state
        .destination
        .as_deref()
        .filter(|path| !path.trim().is_empty())
        .unwrap_or("未设置")
        .to_string();

    // -- Appearance section: brightness and palette are independent. --
    let theme_mode = render_value_entry(
        "主题",
        app.settings_state.theme_mode.label(),
        "select-theme-mode",
        layout,
        cx,
        |this, window, cx| {
            this.open_settings_choice_dialog(
                "主题",
                THEME_MODE_OPTIONS,
                this.settings_state.theme_mode.label(),
                window,
                cx,
                |this, value, cx| {
                    this.settings_state.theme_mode = match value {
                        "浅色" => ThemeMode::Light,
                        "深色" => ThemeMode::Dark,
                        _ => ThemeMode::System,
                    };
                    this.apply_theme(cx);
                    this.persist_settings();
                },
            );
        },
    );
    let color_mode = render_value_entry(
        "配色",
        app.settings_state.color_mode.label(),
        "select-color-mode",
        layout,
        cx,
        |this, window, cx| {
            this.open_settings_choice_dialog(
                "配色",
                COLOR_MODE_OPTIONS,
                this.settings_state.color_mode.label(),
                window,
                cx,
                |this, value, cx| {
                    this.settings_state.color_mode = match value {
                        "LocalSend" => ColorMode::LocalSend,
                        "OLED" => ColorMode::Oled,
                        "自定义" => ColorMode::Custom,
                        _ => ColorMode::System,
                    };
                    this.apply_theme(cx);
                    this.persist_settings();
                },
            );
        },
    );
    let mut appearance_children = vec![theme_mode, color_mode];
    if app.settings_state.color_mode == ColorMode::Custom {
        let seed = app.settings_state.theme().seed();
        appearance_children.push(
            settings_row(layout)
                .id("edit-theme-color")
                .cursor_pointer()
                .on_click(
                    cx.listener(|this, _, window, cx| this.open_theme_color_dialog(window, cx)),
                )
                .child(settings_label("主题色", cx))
                .child(
                    div()
                        .size(px(20.))
                        .rounded_full()
                        .bg(seed)
                        .border_1()
                        .border_color(cx.theme().border),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(crate::ui::theme::accent_color_hex(seed)),
                )
                .child(settings_chevron(cx))
                .into_any_element(),
        );
    }
    if app.settings_state.color_mode == ColorMode::Oled {
        appearance_children.push(
            div()
                .py(px(8.))
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child("深色主题下使用纯黑背景")
                .into_any_element(),
        );
    }
    if advanced {
        let layout_pref = current_layout_preference();
        appearance_children.push(render_value_entry(
            "界面形态",
            layout_pref.label(),
            "select-layout-preference",
            layout,
            cx,
            |this, window, cx| {
                let selected = current_layout_preference().label();
                this.open_settings_choice_dialog(
                    "界面形态",
                    LayoutPreference::OPTIONS,
                    selected,
                    window,
                    cx,
                    |_this, value, cx| {
                        set_layout_preference(LayoutPreference::from_label(value));
                        cx.notify();
                    },
                );
            },
        ));
    }
    let appearance = render_settings_section("外观", layout, cx, appearance_children);

    // -- Receive section --
    let require_pin = app.settings_state.require_pin;
    let masked_pin = if app.settings_state.receive_pin.is_empty() {
        "未设置".to_string()
    } else {
        "*".repeat(app.settings_state.receive_pin.chars().count().min(12))
    };
    let r1 = render_boolean_entry(
        "接收需要 PIN",
        require_pin,
        "toggle-require-pin",
        layout,
        cx,
        |this, cx| {
            this.settings_state.require_pin = !this.settings_state.require_pin;
            this.sync_server_config_to_runtime(cx);
            this.persist_settings();
        },
    );
    let r2 = render_value_entry(
        "接收 PIN",
        &masked_pin,
        "receive-pin-input",
        layout,
        cx,
        |this, window, cx| {
            this.open_receive_pin_dialog(window, cx);
        },
    );
    let quick_save_entry = render_boolean_entry(
        "自动接受(全部)",
        quick_save,
        "toggle-quick-save",
        layout,
        cx,
        |this, _cx| {
            this.settings_state.quick_save = !this.settings_state.quick_save;
            if this.settings_state.quick_save {
                this.settings_state.quick_save_favorites = false;
                this.receive_state.quick_save_mode = super::QuickSaveMode::On;
            } else if !this.settings_state.quick_save_favorites {
                this.receive_state.quick_save_mode = super::QuickSaveMode::Off;
            }
            this.persist_settings();
        },
    );
    let quick_save_fav_entry = render_boolean_entry(
        "自动接受(仅收藏夹)",
        quick_save_favorites,
        "toggle-quick-save-favorites",
        layout,
        cx,
        |this, _cx| {
            this.settings_state.quick_save_favorites = !this.settings_state.quick_save_favorites;
            if this.settings_state.quick_save_favorites {
                this.settings_state.quick_save = false;
                this.receive_state.quick_save_mode = super::QuickSaveMode::Favorites;
            } else if !this.settings_state.quick_save {
                this.receive_state.quick_save_mode = super::QuickSaveMode::Off;
            }
            this.persist_settings();
        },
    );
    let auto_finish_entry = render_boolean_entry(
        "自动完成",
        auto_finish,
        "toggle-auto-finish",
        layout,
        cx,
        |this, _cx| {
            this.settings_state.auto_finish = !this.settings_state.auto_finish;
            this.persist_settings();
        },
    );
    let save_to_history_entry = render_boolean_entry(
        "保存到历史",
        save_to_history,
        "toggle-save-to-history",
        layout,
        cx,
        |this, _cx| {
            this.settings_state.save_to_history = !this.settings_state.save_to_history;
            this.persist_settings();
        },
    );
    let mut receive_children: Vec<AnyElement> = vec![
        r1,
        quick_save_entry,
        quick_save_fav_entry,
        auto_finish_entry,
        save_to_history_entry,
    ];
    if supports_save_directory {
        receive_children.push(render_value_entry(
            "保存目录",
            &save_directory,
            "receive-save-directory",
            layout,
            cx,
            |this, window, cx| {
                this.pick_receive_destination(window, cx);
            },
        ));
    }
    if require_pin {
        receive_children.push(r2);
    }
    let receive = render_settings_section("接收", layout, cx, receive_children);

    // -- Send section (align with LocalSend advanced settings) --
    let send_mode = render_value_entry(
        "默认发送模式",
        HomePage::send_mode_setting_label(app.settings_state.send_mode_default),
        "select-send-mode-default",
        layout,
        cx,
        |this, window, cx| {
            let selected = HomePage::send_mode_setting_label(this.settings_state.send_mode_default)
                .to_string();
            this.open_settings_choice_dialog(
                "默认发送模式",
                SEND_MODE_OPTIONS,
                selected,
                window,
                cx,
                |this, value, cx| {
                    match value {
                        "多设备" => this.apply_send_mode_default(SendMode::Multiple),
                        "链接分享" => this.apply_send_mode_default(SendMode::Link),
                        _ => this.apply_send_mode_default(SendMode::Single),
                    }
                    cx.notify();
                },
            );
        },
    );
    let share_link = render_boolean_entry(
        "分享链接自动接受",
        share_link_auto_accept,
        "toggle-share-link-auto-accept",
        layout,
        cx,
        |this, _cx| {
            this.settings_state.share_via_link_auto_accept =
                !this.settings_state.share_via_link_auto_accept;
            this.persist_settings();
        },
    );
    let send = render_settings_section("发送", layout, cx, vec![send_mode, share_link]);

    // -- Network section --
    let server_status = if !server_running {
        "离线"
    } else if server_paused {
        "已暂停"
    } else {
        "运行中"
    };
    let can_pause = server_running && !server_paused;
    let server_controls = settings_row(layout)
        .child(settings_label("服务器", cx))
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(server_status),
        )
        .child(
            h_flex()
                .items_center()
                .gap(px(2.))
                .child(
                    div()
                        .id("server-start")
                        .w(px(36.))
                        .h(px(36.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _ev, _win, cx| {
                            this.trigger_server_refresh_feedback(cx);
                            if this.settings_state.server_paused {
                                this.resume_local_server(cx);
                            } else if this.settings_state.server_running {
                                this.restart_local_server_with_current_config(cx);
                            } else {
                                this.start_local_server(cx);
                            }
                        }))
                        .child(if server_paused {
                            app_icon(paths::PLAY, Size::Small, cx.theme().foreground)
                                .into_any_element()
                        } else {
                            render_refresh_icon(server_refreshing, animations, cx)
                        }),
                )
                .child(
                    div()
                        .id("server-stop")
                        .w(px(36.))
                        .h(px(36.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(can_pause, |this| {
                            this.cursor_pointer()
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    this.pause_local_server(cx);
                                }))
                        })
                        .child(app_icon(
                            paths::PAUSE,
                            Size::Small,
                            if can_pause {
                                cx.theme().foreground
                            } else {
                                cx.theme().muted_foreground.opacity(0.35)
                            },
                        )),
                ),
        )
        .into_any_element();

    let n1 = render_value_entry(
        "别名",
        &server_alias,
        "alias-input",
        layout,
        cx,
        |this, window, cx| {
            this.open_server_alias_dialog(window, cx);
        },
    );
    let n2 = render_value_entry(
        "端口",
        &server_port.to_string(),
        "port-input",
        layout,
        cx,
        |this, window, cx| {
            this.open_server_port_dialog(window, cx);
        },
    );
    let mut network_children: Vec<AnyElement> = vec![server_controls, n1, n2];
    if advanced {
        let device_type_entry = render_value_entry(
            "设备类型",
            device_type_display(&app.settings_state.device_type),
            "select-device-type",
            layout,
            cx,
            |this, window, cx| {
                let selected = device_type_display(&this.settings_state.device_type).to_string();
                this.open_settings_choice_dialog(
                    "设备类型",
                    DEVICE_TYPE_OPTIONS,
                    selected,
                    window,
                    cx,
                    |this, value, cx| {
                        this.settings_state.device_type = value.to_string();
                        this.sync_server_config_to_runtime(cx);
                        this.persist_settings();
                        cx.notify();
                    },
                );
            },
        );
        let device_model_entry = render_value_entry(
            "设备型号",
            device_model_display(&app.settings_state.device_model),
            "select-device-model",
            layout,
            cx,
            |this, window, cx| {
                let selected = device_model_display(&this.settings_state.device_model).to_string();
                this.open_settings_choice_dialog(
                    "设备型号",
                    DEVICE_MODEL_OPTIONS,
                    selected,
                    window,
                    cx,
                    |this, value, cx| {
                        let next_model = if value == "自动" {
                            String::new()
                        } else {
                            value.to_string()
                        };
                        if this.settings_state.device_model != next_model {
                            this.settings_state.device_model = next_model;
                            this.sync_server_config_to_runtime(cx);
                            this.persist_settings();
                        }
                        cx.notify();
                    },
                );
            },
        );
        let n3 = render_boolean_entry(
            "加密",
            app.settings_state.encryption,
            "toggle-encryption",
            layout,
            cx,
            |this, cx| {
                this.settings_state.encryption = !this.settings_state.encryption;
                this.sync_server_config_to_runtime(cx);
                this.restart_local_server_with_current_config(cx);
                this.persist_settings();
            },
        );
        let discovery_timeout_entry = render_value_entry(
            "发现超时(ms)",
            &app.settings_state.discovery_timeout.to_string(),
            "discovery-timeout",
            layout,
            cx,
            |this, window, cx| {
                this.open_discovery_timeout_dialog(window, cx);
            },
        );
        let discovery_target_subnets_label =
            if app.settings_state.discovery_target_subnets.is_empty() {
                "未设置".to_string()
            } else {
                format!("{} 条", app.settings_state.discovery_target_subnets.len())
            };
        let discovery_target_subnets_entry = render_value_entry(
            "发现目标网段",
            &discovery_target_subnets_label,
            "discovery-target-subnets",
            layout,
            cx,
            |this, window, cx| {
                this.open_discovery_target_subnets_dialog(window, cx);
            },
        );
        let multicast_entry = render_value_entry(
            "组播地址",
            &app.settings_state.multicast_group,
            "multicast-group",
            layout,
            cx,
            |this, window, cx| {
                this.open_multicast_group_dialog(window, cx);
            },
        );
        let n4 = render_value_entry(
            "网络接口模式",
            network_filter_mode_label(app.settings_state.network_filter_mode),
            "select-network-mode",
            layout,
            cx,
            |this, window, cx| {
                let selected =
                    network_filter_mode_label(this.settings_state.network_filter_mode).to_string();
                this.open_settings_choice_dialog(
                    "网络接口模式",
                    NETWORK_FILTER_OPTIONS,
                    selected,
                    window,
                    cx,
                    |this, value, cx| {
                        this.settings_state.network_filter_mode = match value {
                            "白名单" => NetworkFilterMode::Whitelist,
                            "黑名单" => NetworkFilterMode::Blacklist,
                            _ => NetworkFilterMode::All,
                        };
                        this.sync_server_config_to_runtime(cx);
                        this.persist_settings();
                        cx.notify();
                    },
                );
            },
        );
        let n5 = render_nav_entry(
            "网络接口规则",
            "network-rules",
            layout,
            cx,
            |this, window, cx| {
                this.open_network_filters_dialog(window, cx);
            },
        );
        network_children.push(device_type_entry);
        network_children.push(device_model_entry);
        network_children.push(n3);
        network_children.push(discovery_timeout_entry);
        network_children.push(discovery_target_subnets_entry);
        network_children.push(multicast_entry);
        network_children.push(n4);
        network_children.push(n5);
    }
    let network = render_settings_section("网络", layout, cx, network_children);

    let o1 = render_nav_entry("关于", "about", layout, cx, |this, _window, cx| {
        this.navigate_to(routes::SETTINGS_ABOUT, cx);
    });
    let o2 = render_nav_entry("支持", "donate", layout, cx, |this, _window, cx| {
        this.navigate_to(routes::SETTINGS_DONATE, cx);
    });
    let o3 = render_nav_entry(
        "开源协议",
        "open-source-licenses",
        layout,
        cx,
        |this, _window, cx| {
            this.navigate_to(routes::SETTINGS_OPEN_SOURCE_LICENSES, cx);
        },
    );
    let o4 = render_nav_entry(
        "更新日志",
        "changelog",
        layout,
        cx,
        |this, _window, cx| {
            this.navigate_to(routes::SETTINGS_CHANGELOG, cx);
        },
    );
    let advanced_entry = render_boolean_entry(
        "高级设置",
        advanced,
        "toggle-advanced-settings",
        layout,
        cx,
        |this, _cx| {
            this.settings_state.advanced = !this.settings_state.advanced;
            this.persist_settings();
        },
    );
    let other = render_settings_section("其他", layout, cx, vec![o1, o2, o3, o4, advanced_entry]);

    // -- About section --
    let about = v_flex()
        .gap(px(2.))
        .items_center()
        .pt(px(4.))
        .pb(px(12.))
        .child(Logo::new().size(56.).with_text(true))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .text_center()
                .child(format!(
                    "Version {} · \u{00a9} 2025 NearSend",
                    crate::APP_VERSION
                )),
        )
        .into_any_element();

    // -- Assemble page --
    let content = if two_column {
        v_flex()
            .w_full()
            .max_w(px(1080.))
            .mx_auto()
            .px(layout.page_padding)
            .py(px(20.))
            .gap(px(20.))
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(px(20.))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(spacing::MD)
                            .child(appearance)
                            .child(receive)
                            .when(advanced, |this| this.child(send)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(spacing::MD)
                            .child(network)
                            .child(other),
                    ),
            )
            .child(about)
            .into_any_element()
    } else {
        v_flex()
            .w_full()
            .max_w(layout.content_max_width(720.))
            .mx_auto()
            .px(layout.page_padding)
            .py(px(16.))
            .gap(spacing::MD)
            .child(appearance)
            .child(receive)
            .when(advanced, |this| this.child(send))
            .child(network)
            .child(other)
            .child(about)
            .into_any_element()
    };

    v_flex()
        .size_full()
        .bg(page_canvas_bg(cx))
        .child(tab_header("设置", None, div(), layout, cx))
        .child(
            div()
                .id("settings-scroll")
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .overflow_y_scroll()
                .lock_scroll_axis()
                .child(content),
        )
        .into_any_element()
}
