//! Send tab: select content type, review selected files, and send to nearby devices.

use super::{HomePage, SelectedFileInfo, SendMode};
use crate::ui::components::chrome::{
    circle_icon_slot, page_canvas_bg, section_title, surface_card_for, tab_header,
    CircleIconTrigger,
};
use crate::ui::components::{
    device_card::DeviceCard, device_placeholder::DevicePlaceholder,
    opacity_slideshow::OpacitySlideshow,
};
use crate::ui::icons::{app_icon, paths};
use crate::ui::responsive::ResponsiveLayout;
use crate::ui::routes;
use crate::ui::theme::radius;
use crate::ui::utils::format_file_size;
use gpui::{
    div, percentage, prelude::*, px, Anchor, Animation, AnimationExt as _, AnyElement, Context,
    Transformation, Window,
};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    popover::Popover,
    v_flex, ActiveTheme as _, Size, StyledExt as _,
};
use std::time::Duration;

fn send_mode_badge_label(mode: SendMode) -> &'static str {
    match mode {
        SendMode::Single => "单接收者",
        SendMode::Multiple => "多接收者",
        SendMode::Link => "链接分享",
    }
}

/// Render a content-type selector tile (File / Folder / Text / Clipboard).
fn render_content_type_tile(
    id: impl Into<gpui::ElementId>,
    icon_path: impl Into<gpui::SharedString>,
    label: &str,
    compact_tile: bool,
    cx: &mut Context<HomePage>,
    on_click: impl Fn(&mut HomePage, &mut Window, &mut Context<HomePage>) + 'static,
) -> AnyElement {
    let icon_path = icon_path.into();
    let fg = cx.theme().foreground;
    let fill = if compact_tile {
        cx.theme().muted.opacity(0.62)
    } else {
        cx.theme().background
    };
    let hover_fill = cx.theme().muted;
    let hover_border = cx.theme().primary.opacity(0.45);
    let tile_height = if compact_tile { px(72.) } else { px(78.) };

    div()
        .id(id)
        .flex_1()
        .min_w(px(0.))
        .h(tile_height)
        .rounded(if compact_tile { radius::MD } else { radius::LG })
        .border_1()
        .border_color(cx.theme().border.opacity(0.82))
        .bg(fill)
        .hover(move |style| style.bg(hover_fill).border_color(hover_border))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _event, window, cx| {
            on_click(this, window, cx);
        }))
        .child(
            v_flex()
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .gap(px(7.))
                .child(
                    div()
                        .w(px(32.))
                        .h(px(32.))
                        .rounded(radius::SM)
                        .bg(cx.theme().primary.opacity(0.12))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(app_icon(icon_path, Size::Small, cx.theme().primary)),
                )
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_center()
                        .text_color(fg)
                        .child(label.to_string()),
                ),
        )
        .into_any_element()
}

/// Render a circular action button (scan / manual target / favorites).
fn render_action_button(
    id: impl Into<gpui::ElementId>,
    icon_path: impl Into<gpui::SharedString>,
    spinning: bool,
    animations: bool,
    cx: &mut Context<HomePage>,
    on_click: impl Fn(&mut HomePage, &mut Window, &mut Context<HomePage>) + 'static,
) -> AnyElement {
    let icon_path = icon_path.into();
    let icon_el = app_icon(icon_path, Size::Small, cx.theme().foreground);

    let icon_element = if spinning && animations {
        icon_el
            .with_animation(
                "send-action-refresh-spin",
                Animation::new(Duration::from_millis(900)).repeat(),
                |this, delta| this.transform(Transformation::rotate(percentage(delta))),
            )
            .into_any_element()
    } else {
        icon_el.into_any_element()
    };

    div()
        .id(id)
        .cursor_pointer()
        .child(circle_icon_slot(icon_element, cx))
        .on_click(cx.listener(move |this, _event, window, cx| {
            on_click(this, window, cx);
        }))
        .into_any_element()
}

fn render_send_action_bar(
    app: &HomePage,
    home_entity: gpui::Entity<HomePage>,
    cx: &mut Context<HomePage>,
) -> AnyElement {
    let scanning = app.send_state.scanning;
    let animations = app.settings_state.animations;
    let current_mode = app.send_state.send_mode;
    let menu_open = app.send_state.show_send_mode_menu;

    h_flex()
        .gap(px(6.))
        .items_center()
        .flex_none()
        .child(render_action_button(
            "send-scan",
            paths::REFRESH,
            scanning,
            animations,
            cx,
            |this, _window, cx| {
                this.start_discovery_scan(true, cx);
            },
        ))
        .child(render_action_button(
            "send-manual",
            paths::TARGET,
            false,
            animations,
            cx,
            |this, window, cx| {
                if !this.ensure_has_selected_files(window, cx) {
                    return;
                }
                this.open_send_target_dialog(window, cx);
            },
        ))
        .child(render_action_button(
            "send-favorites",
            paths::HEART,
            false,
            animations,
            cx,
            |this, window, cx| {
                this.open_favorites_dialog(window, cx);
            },
        ))
        .child(
            div().flex_none().child(
                Popover::new("send-mode-popover")
                    .anchor(Anchor::TopRight)
                    .overlay_closable(true)
                    .open(menu_open)
                    .on_open_change({
                        let home_entity = home_entity.clone();
                        move |open, _window, cx| {
                            home_entity.update(cx, |this, _cx| {
                                this.send_state.show_send_mode_menu = *open;
                            });
                        }
                    })
                    .trigger(CircleIconTrigger::from_path(
                        "send-mode",
                        paths::SETTINGS,
                        cx,
                    ))
                    .content({
                        let home_entity = home_entity.clone();
                        move |_state, _window, cx| {
                            let home_single = home_entity.clone();
                            let home_multiple = home_entity.clone();
                            let home_link = home_entity.clone();
                            let home_help = home_entity.clone();
                            v_flex()
                                .w(px(248.))
                                .py(px(4.))
                                .gap(px(2.))
                                .child(
                                    div()
                                        .id("send-mode-link-inline")
                                        .w_full()
                                        .h(px(40.))
                                        .px(px(10.))
                                        .rounded_md()
                                        .cursor_pointer()
                                        .on_click(move |_event, window, cx| {
                                            let _ = home_link.update(cx, |this, cx| {
                                                this.send_state.show_send_mode_menu = false;
                                                if this.send_state.selected_files.is_empty() {
                                                    this.open_simple_notice_dialog(
                                                        "请先选择要发送的文件或文本",
                                                        window,
                                                        cx,
                                                    );
                                                    return;
                                                }
                                                this.apply_send_mode_current(SendMode::Link);
                                                this.navigate_to(routes::SEND_LINK, cx);
                                                window.refresh();
                                            });
                                        })
                                        .when(matches!(current_mode, SendMode::Link), |this| {
                                            this.bg(cx.theme().primary.opacity(0.14))
                                        })
                                        .child(
                                            h_flex()
                                                .w_full()
                                                .h_full()
                                                .justify_between()
                                                .items_center()
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .when(
                                                            matches!(current_mode, SendMode::Link),
                                                            |this| this.font_semibold(),
                                                        )
                                                        .child("通过分享链接发送"),
                                                )
                                                .child(if matches!(current_mode, SendMode::Link) {
                                                    app_icon(
                                                        paths::CHECK,
                                                        Size::Small,
                                                        cx.theme().primary,
                                                    )
                                                    .into_any_element()
                                                } else {
                                                    div().w(px(16.)).into_any_element()
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("send-mode-single-inline")
                                        .w_full()
                                        .h(px(40.))
                                        .px(px(10.))
                                        .rounded_md()
                                        .cursor_pointer()
                                        .on_click(move |_event, _window, cx| {
                                            let _ = home_single.update(cx, |this, _| {
                                                this.apply_send_mode_current(SendMode::Single);
                                                this.send_state.show_send_mode_menu = false;
                                            });
                                        })
                                        .when(matches!(current_mode, SendMode::Single), |this| {
                                            this.bg(cx.theme().primary.opacity(0.14))
                                        })
                                        .child(
                                            h_flex()
                                                .w_full()
                                                .h_full()
                                                .justify_between()
                                                .items_center()
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .when(
                                                            matches!(
                                                                current_mode,
                                                                SendMode::Single
                                                            ),
                                                            |this| this.font_semibold(),
                                                        )
                                                        .child("单接收者"),
                                                )
                                                .child(
                                                    if matches!(current_mode, SendMode::Single) {
                                                        app_icon(
                                                            paths::CHECK,
                                                            Size::Small,
                                                            cx.theme().primary,
                                                        )
                                                        .into_any_element()
                                                    } else {
                                                        div().w(px(16.)).into_any_element()
                                                    },
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("send-mode-multiple-inline")
                                        .w_full()
                                        .h(px(40.))
                                        .px(px(10.))
                                        .rounded_md()
                                        .cursor_pointer()
                                        .on_click(move |_event, _window, cx| {
                                            let _ = home_multiple.update(cx, |this, _| {
                                                this.apply_send_mode_current(SendMode::Multiple);
                                                this.send_state.show_send_mode_menu = false;
                                            });
                                        })
                                        .when(matches!(current_mode, SendMode::Multiple), |this| {
                                            this.bg(cx.theme().primary.opacity(0.14))
                                        })
                                        .child(
                                            h_flex()
                                                .w_full()
                                                .h_full()
                                                .justify_between()
                                                .items_center()
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .when(
                                                            matches!(
                                                                current_mode,
                                                                SendMode::Multiple
                                                            ),
                                                            |this| this.font_semibold(),
                                                        )
                                                        .child("多个接收者"),
                                                )
                                                .child(
                                                    if matches!(current_mode, SendMode::Multiple) {
                                                        app_icon(
                                                            paths::CHECK,
                                                            Size::Small,
                                                            cx.theme().primary,
                                                        )
                                                        .into_any_element()
                                                    } else {
                                                        div().w(px(16.)).into_any_element()
                                                    },
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("send-mode-help-inline")
                                        .w_full()
                                        .h(px(38.))
                                        .px(px(10.))
                                        .bg(cx.theme().background.opacity(0.001))
                                        .cursor_pointer()
                                        .on_click(move |_event, window, cx| {
                                            let _ = home_help.update(cx, |this, cx| {
                                                this.send_state.show_send_mode_menu = false;
                                                this.open_send_mode_help_dialog(window, cx);
                                            });
                                        })
                                        .child(
                                            h_flex()
                                                .w_full()
                                                .h_full()
                                                .justify_between()
                                                .items_center()
                                                .child(
                                                    h_flex()
                                                        .items_center()
                                                        .gap(px(8.))
                                                        .child(app_icon(
                                                            paths::INFO,
                                                            Size::Small,
                                                            cx.theme().muted_foreground,
                                                        ))
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .text_color(cx.theme().foreground)
                                                                .child("发送模式说明"),
                                                        ),
                                                )
                                                .child(div().w(px(16.))),
                                        ),
                                )
                        }
                    }),
            ),
        )
        .into_any_element()
}

fn file_kind_icon(file: &SelectedFileInfo) -> &'static str {
    if file.text_content.is_some() {
        return paths::BOOK_OPEN;
    }
    let lower = file.name.to_lowercase();
    if lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".gif")
        || lower.ends_with(".webp")
        || lower.ends_with(".bmp")
        || lower.ends_with(".svg")
    {
        paths::IMAGE
    } else {
        paths::FILE
    }
}

fn file_preview_label(file: &SelectedFileInfo) -> String {
    if let Some(text) = file.text_content.as_ref() {
        let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if collapsed.is_empty() {
            "文本消息".to_string()
        } else {
            collapsed
        }
    } else if file.name.trim().is_empty() {
        "未命名文件".to_string()
    } else {
        file.name.clone()
    }
}

/// Selected-files card shared by compact and wide layouts.
fn render_selected_files_card(
    files: &[SelectedFileInfo],
    total_size: u64,
    layout: ResponsiveLayout,
    cx: &mut Context<HomePage>,
) -> AnyElement {
    let file_count = files.len();
    let two_column = layout.is_two_column();
    let clear_hover = cx.theme().muted;

    let preview_body = if two_column {
        let max_rows = 4usize;
        let remaining = file_count.saturating_sub(max_rows);
        v_flex()
            .w_full()
            .min_w(px(0.))
            .gap(px(6.))
            .children(files.iter().take(max_rows).map(|file| {
                h_flex()
                    .w_full()
                    .min_w(px(0.))
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(radius::SM)
                    .bg(cx.theme().muted.opacity(0.65))
                    .child(app_icon(
                        file_kind_icon(file),
                        Size::XSmall,
                        cx.theme().primary,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .truncate()
                            .text_xs()
                            .font_medium()
                            .text_color(cx.theme().foreground)
                            .child(file_preview_label(file)),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(format_file_size(file.size)),
                    )
            }))
            .when(remaining > 0, |this| {
                this.child(
                    div()
                        .px(px(2.))
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("以及其余 {remaining} 项")),
                )
            })
            .into_any_element()
    } else {
        div()
            .id("send-selected-thumbs")
            .w_full()
            .min_w(px(0.))
            .h(px(40.))
            .overflow_x_scroll()
            .child(
                h_flex()
                    .h(px(40.))
                    .gap(px(8.))
                    .items_center()
                    .children(files.iter().map(|file| {
                        h_flex()
                            .h(px(36.))
                            .max_w(px(164.))
                            .px(px(10.))
                            .gap(px(6.))
                            .items_center()
                            .rounded(radius::SM)
                            .bg(cx.theme().muted.opacity(0.75))
                            .border_1()
                            .border_color(cx.theme().border.opacity(0.6))
                            .flex_none()
                            .child(app_icon(
                                file_kind_icon(file),
                                Size::XSmall,
                                cx.theme().primary,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .truncate()
                                    .text_xs()
                                    .font_medium()
                                    .text_color(cx.theme().foreground)
                                    .child(file_preview_label(file)),
                            )
                    })),
            )
            .into_any_element()
    };

    surface_card_for(layout, cx)
        .min_w(px(0.))
        .flex_none()
        .overflow_hidden()
        .p(px(14.))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.))
                .flex_none()
                .gap(px(10.))
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.))
                        .items_center()
                        .gap(px(8.))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .gap(px(2.))
                                .child(
                                    div()
                                        .w_full()
                                        .min_w(px(0.))
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .truncate()
                                        .child(format!("已选择 {file_count} 个文件")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(format!("总大小 {}", format_file_size(total_size))),
                                ),
                        )
                        .child(
                            div()
                                .id("send-clear-selection")
                                .w(px(32.))
                                .h(px(32.))
                                .rounded_full()
                                .hover(move |style| style.bg(clear_hover))
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_none()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _event, _window, cx| {
                                    this.send_selection_state.update(cx, |state, state_cx| {
                                        state.clear();
                                        state_cx.notify();
                                    });
                                    this.sync_selected_files_from_shared(cx);
                                    cx.notify();
                                }))
                                .child(app_icon(
                                    paths::X,
                                    Size::Small,
                                    cx.theme().muted_foreground,
                                )),
                        ),
                )
                .child(preview_body)
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.))
                        .justify_between()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            Button::new("send-selected-share-link")
                                .outline()
                                .on_click(cx.listener(|this, _event, window, cx| {
                                    this.apply_send_mode_current(SendMode::Link);
                                    this.navigate_to(routes::SEND_LINK, cx);
                                    window.refresh();
                                }))
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap(px(5.))
                                        .child(app_icon(
                                            paths::QR_CODE,
                                            Size::XSmall,
                                            cx.theme().foreground,
                                        ))
                                        .child("链接"),
                                ),
                        )
                        .child(
                            h_flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    Button::new("edit")
                                        .ghost()
                                        .on_click(cx.listener(|this, _event, window, cx| {
                                            this.navigate_to(routes::SEND_FILES, cx);
                                            window.refresh();
                                        }))
                                        .child("编辑"),
                                )
                                .child(
                                    Button::new("add")
                                        .primary()
                                        .on_click(cx.listener(|this, _event, window, cx| {
                                            this.open_add_content_dialog(window, cx);
                                        }))
                                        .child(
                                            h_flex()
                                                .items_center()
                                                .gap(px(5.))
                                                .child(app_icon(
                                                    paths::PLUS,
                                                    Size::Small,
                                                    cx.theme().primary_foreground,
                                                ))
                                                .child("添加"),
                                        ),
                                ),
                        ),
                ),
        )
        .into_any_element()
}

fn render_content_type_tiles(two_column: bool, cx: &mut Context<HomePage>) -> AnyElement {
    let supports_folder = crate::ui::responsive::show_directory_picker_ui();
    let file_tile = render_content_type_tile(
        "content-file",
        paths::FILE,
        "文件",
        two_column,
        cx,
        |this, window, cx| {
            this.handle_pick_content(super::SendContentType::File, window, cx);
        },
    );
    let text_tile = render_content_type_tile(
        "content-text",
        paths::BOOK_OPEN,
        "文本",
        two_column,
        cx,
        |this, window, cx| {
            this.handle_pick_content(super::SendContentType::Text, window, cx);
        },
    );
    let clipboard_tile = render_content_type_tile(
        "content-clipboard",
        paths::COPY,
        "剪贴板",
        two_column,
        cx,
        |this, window, cx| {
            this.handle_pick_content(super::SendContentType::Media, window, cx);
        },
    );

    if two_column {
        let mut tiles = vec![file_tile];
        if supports_folder {
            tiles.push(render_content_type_tile(
                "content-folder",
                paths::FOLDER,
                "文件夹",
                true,
                cx,
                |this, window, cx| {
                    this.handle_pick_content(super::SendContentType::Folder, window, cx);
                },
            ));
        }
        tiles.push(text_tile);
        tiles.push(clipboard_tile);

        let mut grid = v_flex().w_full().gap(px(8.));
        let mut iter = tiles.into_iter();
        while let Some(first) = iter.next() {
            let mut row = h_flex().w_full().gap(px(8.)).child(first);
            if let Some(second) = iter.next() {
                row = row.child(second);
            }
            grid = grid.child(row);
        }
        grid.into_any_element()
    } else {
        h_flex()
            .w_full()
            .min_w(px(0.))
            .gap(px(10.))
            .items_stretch()
            .child(file_tile)
            .when(supports_folder, |this| {
                this.child(render_content_type_tile(
                    "content-folder",
                    paths::FOLDER,
                    "文件夹",
                    false,
                    cx,
                    |this, window, cx| {
                        this.handle_pick_content(super::SendContentType::Folder, window, cx);
                    },
                ))
            })
            .child(text_tile)
            .child(clipboard_tile)
            .into_any_element()
    }
}

fn render_nearby_devices_list(
    app: &HomePage,
    home_entity: gpui::Entity<HomePage>,
    cx: &mut Context<HomePage>,
) -> AnyElement {
    if app.send_state.nearby_devices.is_empty() {
        DevicePlaceholder.into_any_element()
    } else {
        v_flex()
            .gap(px(10.))
            .w_full()
            .children(app.send_state.nearby_devices.iter().map(|device| {
                let home_for_favorite = home_entity.clone();
                let device_for_select = device.clone();
                let token = device.token.clone();
                let is_favorite = app.send_state.favorite_tokens.contains(&token);
                let favorite_device = app.send_state.favorite_devices.get(&token).cloned();
                let endpoint = app.send_state.nearby_endpoints.get(&token);
                let protocol_badge = endpoint
                    .map(|endpoint| {
                        if endpoint.https == Some(true) {
                            "LAN • HTTPS".to_string()
                        } else {
                            "LAN • HTTP".to_string()
                        }
                    })
                    .unwrap_or_else(|| "WebRTC".to_string());
                let ip_suffix_badge = endpoint.and_then(|endpoint| {
                    endpoint
                        .ip
                        .rsplit('.')
                        .find(|segment| !segment.is_empty())
                        .map(|segment| format!("#{}", segment))
                });
                div()
                    .id(format!("device-row-{}", token))
                    .w_full()
                    .on_click(cx.listener(move |this, _event, window, cx| {
                        if this.send_state.suppress_next_nearby_row_click {
                            this.send_state.suppress_next_nearby_row_click = false;
                            return;
                        }
                        let device = device_for_select.clone();
                        if !this.ensure_has_selected_files(window, cx) {
                            return;
                        }
                        this.send_state.target_device = Some(device);
                        if let Some(endpoint) = this
                            .send_state
                            .target_device
                            .as_ref()
                            .and_then(|d| this.send_state.nearby_endpoints.get(&d.token))
                            .cloned()
                        {
                            this.execute_send(endpoint, window, cx);
                        } else {
                            this.send_state.target_ip = None;
                            this.open_send_to_address_dialog(window, cx);
                        }
                    }))
                    .child({
                        let mut card = DeviceCard::new(device.clone())
                            .is_favorite(is_favorite)
                            .protocol_badge(protocol_badge);
                        if let Some(favorite) = favorite_device.clone() {
                            if !favorite.alias.trim().is_empty() {
                                card = card.name_override(favorite.alias);
                            }
                        }
                        if let Some(tag) = ip_suffix_badge {
                            card = card.ip_suffix_badge(tag);
                        }
                        card.on_favorite_tap({
                            let token = token.clone();
                            let device_for_favorite = device.clone();
                            let endpoint_for_favorite = endpoint.cloned();
                            move |_device, window, cx| {
                                home_for_favorite.update(cx, |this, cx| {
                                    this.send_state.suppress_next_nearby_row_click = true;
                                    if this.send_state.favorite_tokens.contains(&token) {
                                        let alias_for_delete = favorite_device
                                            .as_ref()
                                            .map(|item| item.alias.clone())
                                            .unwrap_or_else(|| device_for_favorite.alias.clone());
                                        this.open_confirm_remove_favorite_dialog(
                                            token.clone(),
                                            alias_for_delete,
                                            window,
                                            cx,
                                        );
                                        return;
                                    }
                                    let Some(endpoint) = endpoint_for_favorite.clone() else {
                                        this.open_simple_notice_dialog(
                                            "当前设备地址不可用，暂时无法添加到收藏夹。",
                                            window,
                                            cx,
                                        );
                                        return;
                                    };
                                    this.open_edit_favorite_dialog(
                                        Some(super::send_state::FavoriteDevice {
                                            token: token.clone(),
                                            alias: device_for_favorite.alias.clone(),
                                            ip: endpoint.ip,
                                            port: endpoint.port,
                                            https: endpoint.https == Some(true),
                                            custom_alias: false,
                                        }),
                                        window,
                                        cx,
                                    );
                                });
                            }
                        })
                    })
            }))
            .into_any_element()
    }
}

pub fn render_send_content(
    app: &mut HomePage,
    window: &mut Window,
    cx: &mut Context<HomePage>,
) -> AnyElement {
    let layout = ResponsiveLayout::current_with_sidebar(window, app.sidebar_collapsed, cx);
    let desktop = layout.is_desktop();
    let two_column = layout.is_two_column();
    app.hydrate_nearby_devices_from_cache(cx);

    if !app.send_state.has_scanned_once
        && !app.send_state.scanning
        && app.send_state.nearby_devices.is_empty()
    {
        app.start_discovery_scan(false, cx);
    }

    let selected_files = app.send_state.selected_files.clone();
    let has_files = !selected_files.is_empty();
    let total_size = app.send_state.selected_files_total_size;
    let device_count = app.send_state.nearby_devices.len();
    let scanning = app.send_state.scanning;
    let animations = app.settings_state.animations;
    let home_entity = cx.entity();

    let mode_badge = div()
        .px(px(9.))
        .py(px(3.))
        .rounded(radius::FULL)
        .bg(cx.theme().muted)
        .text_xs()
        .font_medium()
        .text_color(cx.theme().muted_foreground)
        .child(send_mode_badge_label(app.send_state.send_mode))
        .into_any_element();

    let action_bar = render_send_action_bar(app, home_entity.clone(), cx);
    let device_list = render_nearby_devices_list(app, home_entity.clone(), cx);

    let troubleshoot_and_hints = v_flex()
        .w_full()
        .items_center()
        .gap(px(6.))
        .pt(px(6.))
        .pb(px(12.))
        .child(
            Button::new("troubleshoot")
                .ghost()
                .on_click(cx.listener(|this, _event, window, cx| {
                    this.open_simple_notice_dialog(
                        "请确认目标设备与本机在同一 Wi-Fi 网络。",
                        window,
                        cx,
                    );
                }))
                .child("故障排查"),
        )
        .child(
            OpacitySlideshow::new(vec![
                "选择文件并点击附近设备即可发送".to_string(),
                "请确保两台设备在同一局域网中".to_string(),
            ])
            .duration_millis(6000)
            .switch_duration_millis(300)
            .running(animations),
        );

    let header_trailing = if desktop {
        action_bar
    } else {
        div().into_any_element()
    };

    let body = if two_column {
        let left_width = if layout.is_pointer_desktop() {
            px(356.)
        } else {
            px(336.)
        };
        let picker_card = surface_card_for(layout, cx).p(px(16.)).child(
            v_flex()
                .w_full()
                .gap(px(12.))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(cx.theme().foreground)
                        .child("选择内容"),
                )
                .child(render_content_type_tiles(true, cx)),
        );

        let selection_panel = if has_files {
            render_selected_files_card(&selected_files, total_size, layout, cx)
        } else {
            surface_card_for(layout, cx)
                .p(px(18.))
                .child(
                    v_flex()
                        .w_full()
                        .items_center()
                        .gap(px(6.))
                        .py(px(10.))
                        .child(
                            div()
                                .w(px(40.))
                                .h(px(40.))
                                .rounded_full()
                                .bg(cx.theme().muted)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(app_icon(
                                    paths::UPLOAD,
                                    Size::Small,
                                    cx.theme().muted_foreground,
                                )),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(cx.theme().foreground)
                                .child("尚未选择内容"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_center()
                                .text_color(cx.theme().muted_foreground)
                                .child("点击上方卡片添加文件、文件夹或文本"),
                        ),
                )
                .into_any_element()
        };

        let status_pill = if scanning {
            "正在扫描..."
        } else if device_count > 0 {
            "在线"
        } else {
            "等待发现"
        };

        h_flex()
            .w_full()
            .max_w(px(1080.))
            .mx_auto()
            .p(layout.page_padding)
            .items_start()
            .gap(px(20.))
            .child(
                v_flex()
                    .w(left_width)
                    .flex_none()
                    .gap(px(16.))
                    .child(picker_card)
                    .child(selection_panel),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(12.))
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .child(section_title("附近的设备", cx))
                            .child(
                                div()
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded(radius::FULL)
                                    .bg(if device_count > 0 {
                                        cx.theme().primary.opacity(0.12)
                                    } else {
                                        cx.theme().muted
                                    })
                                    .text_xs()
                                    .font_medium()
                                    .text_color(if device_count > 0 {
                                        cx.theme().primary
                                    } else {
                                        cx.theme().muted_foreground
                                    })
                                    .child(if device_count > 0 && !scanning {
                                        format!("{device_count} 台{status_pill}")
                                    } else {
                                        status_pill.to_string()
                                    }),
                            ),
                    )
                    .child(device_list)
                    .child(troubleshoot_and_hints),
            )
            .into_any_element()
    } else {
        let nearby_actions = if desktop {
            div().into_any_element()
        } else {
            render_send_action_bar(app, home_entity.clone(), cx)
        };

        v_flex()
            .w_full()
            .min_w(px(0.))
            .max_w(layout.content_max_width(720.))
            .mx_auto()
            .p(layout.page_padding)
            .gap(px(16.))
            .child(
                v_flex()
                    .w_full()
                    .gap(px(10.))
                    .child(section_title("选择", cx))
                    .child(render_content_type_tiles(false, cx)),
            )
            .when(has_files, |this| {
                this.child(render_selected_files_card(
                    &selected_files,
                    total_size,
                    layout,
                    cx,
                ))
            })
            .child(
                v_flex()
                    .w_full()
                    .gap(px(10.))
                    .child(
                        h_flex()
                            .w_full()
                            .min_w(px(0.))
                            .gap(px(10.))
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(section_title("附近的设备", cx)),
                            )
                            .child(nearby_actions),
                    )
                    .child(device_list),
            )
            .child(troubleshoot_and_hints)
            .into_any_element()
    };

    v_flex()
        .size_full()
        .bg(page_canvas_bg(cx))
        .child(tab_header(
            "发送",
            Some(mode_badge),
            header_trailing,
            layout,
            cx,
        ))
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .min_w(px(0.))
                .overflow_x_hidden()
                .overflow_y_scrollbar()
                .child(body),
        )
        .into_any_element()
}
