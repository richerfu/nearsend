use crate::core::share_links::SharedEntry;
use crate::ui::components::chrome::{
    back_icon_button, dialog_title, header_icon_button, page_canvas_bg, page_header,
    surface_card_for,
};
use crate::ui::components::switch::Switch;
use crate::ui::icons::{app_icon, paths};
use crate::ui::pages::HomePage;
use crate::ui::responsive::ResponsiveLayout;
use crate::ui::router_history::NavigationRegistry;
use crate::ui::routes;
use crate::ui::theme::radius;
use gpui::{div, hsla, prelude::*, px, AnyElement, Context, Entity, Window};
use gpui_component::input::{Input, InputState};
use gpui_component::notification::Notification;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{
    button::{Button, ButtonVariants as _},
    dialog::{DialogAction, DialogClose, DialogFooter},
    h_flex, v_flex, ActiveTheme as _, Sizable as _, Size, StyledExt as _, WindowExt as _,
};
use qrcode::types::Color;
use qrcode::QrCode;
use std::collections::HashMap;
use std::time::Duration;

struct CachedQr {
    size: usize,
    modules: Vec<bool>,
}

pub struct WebSendPage {
    pub root: Option<Entity<crate::app::AppRoot>>,
    home_entity: Entity<HomePage>,
    share_links: Vec<String>,
    share_id: Option<String>,
    error_text: Option<String>,
    qr_cache: HashMap<String, CachedQr>,
}

impl WebSendPage {
    pub fn new(root: Entity<crate::app::AppRoot>, home_entity: Entity<HomePage>) -> Self {
        Self {
            root: Some(root),
            home_entity,
            share_links: Vec::new(),
            share_id: None,
            error_text: None,
            qr_cache: HashMap::new(),
        }
    }

    fn build_links_for_home(home: &HomePage, share_id: &str) -> Vec<String> {
        let scheme = if home.settings_state.encryption {
            "https"
        } else {
            "http"
        };
        let mut hosts = home.send_state.local_ips.clone();
        if hosts.is_empty() {
            hosts.push("127.0.0.1".to_string());
        }
        let pin_query = if home.settings_state.require_pin {
            let pin = home.settings_state.receive_pin.trim();
            if pin.is_empty() {
                String::new()
            } else {
                format!("?pin={}", urlencoding::encode(pin))
            }
        } else {
            String::new()
        };
        hosts
            .into_iter()
            .map(|host| {
                format!(
                    "{}://{}:{}/share/{}{}",
                    scheme, host, home.settings_state.server_port, share_id, pin_query
                )
            })
            .collect()
    }

    fn refresh_links_from_share_id(&mut self, cx: &mut Context<Self>) {
        let Some(share_id) = self.share_id.clone() else {
            self.share_links.clear();
            return;
        };
        let mut links = Vec::new();
        let _ = self.home_entity.update(cx, |home, _| {
            links = Self::build_links_for_home(home, &share_id);
        });
        self.share_links = links;
        self.qr_cache
            .retain(|link, _| self.share_links.contains(link));
    }

    fn ensure_share_link(&mut self, cx: &mut Context<Self>) {
        if self.share_id.is_some() || self.error_text.is_some() {
            return;
        }
        let mut generated_id: Option<String> = None;
        let mut generated_error: Option<String> = None;
        let _ = self.home_entity.update(cx, |home, _cx| {
            if home.send_state.selected_files.is_empty() {
                generated_error = Some("请先选择要发送的文件或文本".to_string());
                return;
            }
            let mut entries = Vec::new();
            for file in &home.send_state.selected_files {
                if let Some(text) = &file.text_content {
                    entries.push(SharedEntry::Text {
                        name: if file.name.is_empty() {
                            "message.txt".to_string()
                        } else {
                            file.name.clone()
                        },
                        content: text.clone(),
                    });
                } else {
                    entries.push(SharedEntry::File {
                        name: file.name.clone(),
                        path: file.path.clone(),
                        file_type: file.file_type.clone(),
                    });
                }
            }
            let Some(share_id) = crate::core::share_links::create_share(entries) else {
                generated_error = Some("创建分享链接失败".to_string());
                return;
            };
            generated_id = Some(share_id);
        });
        self.share_id = generated_id;
        self.error_text = generated_error;
        self.refresh_links_from_share_id(cx);
    }

    fn regenerate_share_link(&mut self, cx: &mut Context<Self>) {
        self.share_id = None;
        self.share_links.clear();
        self.error_text = None;
        self.qr_cache.clear();
        self.ensure_share_link(cx);
    }

    fn update_share_link_auto_accept(&mut self, value: bool, cx: &mut Context<Self>) {
        let _ = self.home_entity.update(cx, |home, _cx| {
            home.settings_state.share_via_link_auto_accept = value;
            home.persist_settings();
        });
    }

    fn update_require_pin(&mut self, enabled: bool, cx: &mut Context<Self>) {
        let _ = self.home_entity.update(cx, |home, _cx| {
            home.settings_state.require_pin = enabled;
            if enabled && home.settings_state.receive_pin.trim().is_empty() {
                home.settings_state.receive_pin = "123456".to_string();
            }
            home.persist_settings();
            let require_pin = home.settings_state.require_pin;
            let receive_pin = home.settings_state.receive_pin.clone();
            let server_entity = home.app_state.read(_cx).server.clone();
            let tokio_handle = home.app_state.read(_cx).tokio_handle.clone();
            server_entity.update(_cx, |server, _| {
                server.set_receive_pin_config(require_pin, receive_pin, &tokio_handle);
            });
        });
        self.refresh_links_from_share_id(cx);
    }

    fn update_link_encryption(&mut self, enabled: bool, cx: &mut Context<Self>) {
        let _ = self.home_entity.update(cx, |home, _cx| {
            home.settings_state.encryption = enabled;
            home.persist_settings();
            home.restart_local_server_with_current_config(_cx);
        });
        self.refresh_links_from_share_id(cx);
    }

    fn open_pin_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialog_width = ResponsiveLayout::current(window, cx).dialog_width(360.0);
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("输入访问 PIN"));
        let current = self.home_entity.read(cx).settings_state.receive_pin.clone();
        input.update(cx, |state, cx| state.set_value(current, window, cx));
        let page = cx.entity();
        window.open_dialog(cx, move |dialog, _window, _cx| {
            let input_for_ok = input.clone();
            let page_for_ok = page.clone();
            dialog
                .title(dialog_title("设置访问 PIN"))
                .overlay(true)
                .w(dialog_width)
                .child(
                    div()
                        .w_full()
                        .child(Input::new(&input).appearance(true).large()),
                )
                .button_props(
                    gpui_component::dialog::DialogButtonProps::default()
                        .ok_text("保存")
                        .show_cancel(true)
                        .cancel_text("取消"),
                )
                .footer(build_confirm_dialog_footer("web-send-pin", "保存", "取消"))
                .on_ok(move |_event, window, cx| {
                    let pin = input_for_ok.read(cx).value().trim().to_string();
                    if pin.is_empty() {
                        return false;
                    }
                    page_for_ok.update(cx, |this, cx| {
                        let _ = this.home_entity.update(cx, |home, _cx| {
                            home.settings_state.receive_pin = pin.clone();
                            home.settings_state.require_pin = true;
                            home.persist_settings();
                            let server_entity = home.app_state.read(_cx).server.clone();
                            let tokio_handle = home.app_state.read(_cx).tokio_handle.clone();
                            server_entity.update(_cx, |server, _| {
                                server.set_receive_pin_config(true, pin.clone(), &tokio_handle);
                            });
                        });
                        this.refresh_links_from_share_id(cx);
                        window.close_dialog(cx);
                    });
                    true
                })
        });
    }

    fn open_notice_dialog(&self, msg: &str, window: &mut Window, cx: &mut Context<Self>) {
        let dialog_width = ResponsiveLayout::current(window, cx).dialog_width(340.0);
        let text = msg.to_string();
        window.open_dialog(cx, move |dialog, _window, _cx| {
            dialog
                .title(dialog_title("提示"))
                .overlay(true)
                .w(dialog_width)
                .child(div().w_full().text_sm().child(text.clone()))
                .footer(build_alert_dialog_footer("web-send-notice", "确定"))
                .button_props(gpui_component::dialog::DialogButtonProps::default().ok_text("确定"))
        });
    }

    fn show_copy_success_toast(&self, window: &mut Window, cx: &mut Context<Self>) {
        struct CopySuccessToast;
        window.push_notification(
            Notification::new()
                .id::<CopySuccessToast>()
                .autohide(false)
                .content(|_, _, _| {
                    div()
                        .w_full()
                        .text_xs()
                        .text_center()
                        .child("复制成功")
                        .into_any_element()
                })
                .w(px(92.))
                .py(px(4.))
                .px(px(10.))
                .rounded_full()
                .shadow_none()
                .border_color(hsla(0.0, 0.0, 0.0, 0.0))
                .bg(hsla(0.0, 0.0, 0.12, 0.92))
                .text_color(hsla(0.0, 0.0, 1.0, 0.96)),
            cx,
        );
        let window_handle = window.window_handle();
        let tokio_handle = self
            .home_entity
            .read(cx)
            .app_state
            .read(cx)
            .tokio_handle
            .clone();
        let dismiss = tokio_handle.spawn(async move {
            tokio::time::sleep(Duration::from_millis(1500)).await;
        });
        cx.spawn(async move |_this, cx| {
            let _ = dismiss.await;
            let _ = window_handle.update(cx, |_, window, cx| {
                window.remove_notification::<CopySuccessToast>(cx);
            });
        })
        .detach();
    }

    fn make_compact_qr(content: &str) -> Option<CachedQr> {
        let qr = QrCode::new(content.as_bytes()).ok()?;
        let src_width = qr.width();
        let src = qr.to_colors();
        let border = 2usize;
        let dst_size = src_width + border * 2;
        let mut modules = vec![false; dst_size * dst_size];
        for y in 0..dst_size {
            for x in 0..dst_size {
                if x >= border && x < border + src_width && y >= border && y < border + src_width {
                    let sx = x - border;
                    let sy = y - border;
                    modules[y * dst_size + x] = src[sy * src_width + sx] == Color::Dark;
                }
            }
        }
        Some(CachedQr {
            size: dst_size,
            modules,
        })
    }

    fn cached_qr_for(&mut self, link: &str) -> CachedQr {
        if let Some(cached) = self.qr_cache.get(link) {
            CachedQr {
                size: cached.size,
                modules: cached.modules.clone(),
            }
        } else {
            let generated = Self::make_compact_qr(link).unwrap_or_else(|| CachedQr {
                size: 1,
                modules: vec![false],
            });
            self.qr_cache.insert(
                link.to_string(),
                CachedQr {
                    size: generated.size,
                    modules: generated.modules.clone(),
                },
            );
            generated
        }
    }

    fn open_qr_dialog(
        &mut self,
        link: &str,
        pin_hint: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dialog_width = ResponsiveLayout::current(window, cx).dialog_width(360.0);
        let cached_qr = self.cached_qr_for(link);
        let qr_size = cached_qr.size;
        let qr_modules = cached_qr.modules;
        let module_px = ((220.0 / qr_size as f32).floor()).clamp(3.0, 7.0);
        let qr_box_px = module_px * qr_size as f32;
        let link_text = link.to_string();
        window.open_dialog(cx, move |dialog, _window, _cx| {
            dialog
                .title(dialog_title("分享链接二维码"))
                .overlay(true)
                .w(dialog_width)
                .child(
                    v_flex()
                        .w_full()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .w_full()
                                .max_w(px(300.))
                                .overflow_hidden()
                                .text_xs()
                                .text_color(_cx.theme().muted_foreground)
                                .truncate()
                                .child(link_text.clone()),
                        )
                        .child(
                            div()
                                .w_full()
                                .max_w(px(300.))
                                .rounded_md()
                                .bg(_cx.theme().muted)
                                .p(px(8.))
                                .child(
                                    div().w_full().flex().justify_center().child(
                                        v_flex()
                                            .rounded_sm()
                                            .border_1()
                                            .border_color(_cx.theme().border)
                                            .bg(_cx.theme().background)
                                            .p(px(6.))
                                            .w(px(qr_box_px))
                                            .h(px(qr_box_px))
                                            .children((0..qr_size).map(|row| {
                                                h_flex()
                                                    .w_full()
                                                    .h(px(module_px))
                                                    .gap(px(0.))
                                                    .children((0..qr_size).map(|col| {
                                                        let dark = qr_modules[row * qr_size + col];
                                                        div().w(px(module_px)).h(px(module_px)).bg(
                                                            if dark {
                                                                _cx.theme().foreground
                                                            } else {
                                                                _cx.theme().background
                                                            },
                                                        )
                                                    }))
                                            })),
                                    ),
                                ),
                        )
                        .when_some(pin_hint.clone(), |this, pin| {
                            this.child(
                                div()
                                    .text_sm()
                                    .text_color(_cx.theme().foreground)
                                    .child(format!("访问 PIN：{}", pin)),
                            )
                        }),
                )
                .footer(build_alert_dialog_footer("web-send-qr", "关闭"))
                .button_props(gpui_component::dialog::DialogButtonProps::default().ok_text("关闭"))
        });
    }
}

fn build_confirm_dialog_footer(id_prefix: &str, ok_text: &str, cancel_text: &str) -> DialogFooter {
    DialogFooter::new()
        .child(
            DialogClose::new()
                .child(Button::new(format!("{id_prefix}-cancel")).label(cancel_text.to_string())),
        )
        .child(
            DialogAction::new().child(
                Button::new(format!("{id_prefix}-ok"))
                    .label(ok_text.to_string())
                    .primary(),
            ),
        )
}

fn build_alert_dialog_footer(id_prefix: &str, ok_text: &str) -> DialogFooter {
    DialogFooter::new().child(
        DialogAction::new().child(
            Button::new(format!("{id_prefix}-ok"))
                .label(ok_text.to_string())
                .primary(),
        ),
    )
}

fn render_qr_matrix(qr: &CachedQr, target_px: f32, cx: &gpui::App) -> AnyElement {
    let qr_size = qr.size.max(1);
    let module_px = ((target_px / qr_size as f32).floor()).clamp(3.0, 6.0);
    let qr_box_px = module_px * qr_size as f32;
    v_flex()
        .rounded(radius::MD)
        .border_1()
        .border_color(cx.theme().border.opacity(0.8))
        .bg(cx.theme().background)
        .p(px(8.))
        .child(
            v_flex()
                .w(px(qr_box_px))
                .h(px(qr_box_px))
                .children((0..qr_size).map(|row| {
                    h_flex()
                        .w_full()
                        .h(px(module_px))
                        .gap(px(0.))
                        .children((0..qr_size).map(|col| {
                            let dark = qr
                                .modules
                                .get(row * qr_size + col)
                                .copied()
                                .unwrap_or(false);
                            div().w(px(module_px)).h(px(module_px)).bg(if dark {
                                cx.theme().foreground
                            } else {
                                cx.theme().background
                            })
                        }))
                })),
        )
        .into_any_element()
}

fn render_web_toggle_row(
    id: &'static str,
    label: &'static str,
    checked: bool,
    cx: &mut Context<WebSendPage>,
    on_toggle: impl Fn(&mut WebSendPage, bool, &mut Context<WebSendPage>) + 'static,
) -> AnyElement {
    let page = cx.entity();
    let on_toggle = std::rc::Rc::new(on_toggle);
    let on_toggle_row = on_toggle.clone();
    let on_toggle_switch = on_toggle;
    h_flex()
        .id(id)
        .w_full()
        .items_center()
        .min_h(px(46.))
        .child(
            div()
                .id(format!("{id}-label"))
                .flex_1()
                .min_w(px(0.))
                .min_h(px(46.))
                .flex()
                .items_center()
                .pr(px(12.))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _ev, _w, cx| {
                    on_toggle_row(this, !checked, cx);
                    cx.notify();
                }))
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().foreground)
                        .child(label),
                ),
        )
        .child(
            Switch::new(format!("{id}-switch"))
                .checked(checked)
                .large()
                .on_change(move |next, _, cx| {
                    let next = *next;
                    page.update(cx, |this, cx| {
                        on_toggle_switch(this, next, cx);
                        cx.notify();
                    });
                    cx.stop_propagation();
                }),
        )
        .into_any_element()
}

impl gpui::Render for WebSendPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layout = ResponsiveLayout::current(window, cx);
        let two_column = layout.is_two_column();
        self.ensure_share_link(cx);
        let links = self.share_links.clone();
        let error = self.error_text.clone();
        let encryption = self.home_entity.read(cx).settings_state.encryption;
        let auto_accept = self
            .home_entity
            .read(cx)
            .settings_state
            .share_via_link_auto_accept;
        let require_pin = self.home_entity.read(cx).settings_state.require_pin;
        let pin = self.home_entity.read(cx).settings_state.receive_pin.clone();
        let primary_qr = if error.is_none() {
            links
                .first()
                .map(|link| (link.clone(), self.cached_qr_for(link)))
        } else {
            None
        };

        let links_and_qr_panel = v_flex()
            .w_full()
            .min_w(px(0.))
            .gap(px(14.))
            .when_some(error.clone(), |this, err| {
                this.child(
                    div()
                        .rounded(layout.card_radius())
                        .border_1()
                        .border_color(cx.theme().danger.opacity(0.3))
                        .bg(cx.theme().danger.opacity(0.08))
                        .px(px(14.))
                        .py(px(12.))
                        .text_sm()
                        .text_color(cx.theme().danger)
                        .child(err),
                )
            })
            .when_some(primary_qr, |this, (primary_link, qr)| {
                let target_px = if two_column { 188.0 } else { 172.0 };
                this.child(
                    surface_card_for(layout, cx).p(px(18.)).child(
                        v_flex()
                            .w_full()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                h_flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_semibold()
                                            .text_color(cx.theme().foreground)
                                            .child("浏览器扫码下载"),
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
                                div()
                                    .p(px(12.))
                                    .rounded(radius::LG)
                                    .bg(cx.theme().muted.opacity(0.55))
                                    .child(render_qr_matrix(&qr, target_px, cx)),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .max_w(px(360.))
                                    .overflow_hidden()
                                    .truncate()
                                    .text_center()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(primary_link),
                            )
                            .when(require_pin, |this| {
                                this.child(
                                    div()
                                        .px(px(10.))
                                        .py(px(3.))
                                        .rounded(radius::FULL)
                                        .bg(cx.theme().primary.opacity(0.12))
                                        .text_xs()
                                        .font_semibold()
                                        .text_color(cx.theme().primary)
                                        .child(format!("访问 PIN：{pin}")),
                                )
                            }),
                    ),
                )
            })
            .when(error.is_none(), |this| {
                this.child(
                    surface_card_for(layout, cx).p(px(16.)).child(
                        v_flex()
                            .w_full()
                            .gap(px(10.))
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(cx.theme().foreground)
                                    .child("分享地址"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("将下方链接发送给同一局域网内的浏览器即可下载"),
                            )
                            .children(links.iter().enumerate().map(|(index, link)| {
                                let copy_link_text = link.clone();
                                let qr_link_text = link.clone();
                                let button_id = format!("web-send-copy-{}", index);
                                let qr_button_id = format!("web-send-qr-{}", index);
                                let pin_hint = if require_pin {
                                    Some(pin.clone())
                                } else {
                                    None
                                };
                                h_flex()
                                    .w_full()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .overflow_hidden()
                                            .rounded(radius::SM)
                                            .bg(cx.theme().muted)
                                            .px(px(10.))
                                            .py(px(8.))
                                            .text_xs()
                                            .truncate()
                                            .text_color(cx.theme().foreground)
                                            .child(link.clone()),
                                    )
                                    .child(
                                        Button::new(qr_button_id)
                                            .ghost()
                                            .on_click(cx.listener(
                                                move |this, _event, window, cx| {
                                                    this.open_qr_dialog(
                                                        &qr_link_text,
                                                        pin_hint.clone(),
                                                        window,
                                                        cx,
                                                    );
                                                },
                                            ))
                                            .child(app_icon(
                                                paths::QR_CODE,
                                                Size::Small,
                                                cx.theme().foreground,
                                            )),
                                    )
                                    .child(
                                        Button::new(button_id)
                                            .ghost()
                                            .on_click(cx.listener(
                                                move |this, _event, window, cx| {
                                                    let page = cx.entity();
                                                    let window_handle = window.window_handle();
                                                    let tokio_handle = this
                                                        .home_entity
                                                        .read(cx)
                                                        .app_state
                                                        .read(cx)
                                                        .tokio_handle
                                                        .clone();
                                                    let link_for_copy = copy_link_text.clone();
                                                    let join = tokio_handle.spawn(async move {
                                                        crate::platform::clipboard::write_clipboard_text(
                                                            link_for_copy,
                                                        )
                                                        .await
                                                        .unwrap_or(false)
                                                    });
                                                    cx.spawn(async move |_this, cx| {
                                                        let copied = join.await.unwrap_or(false);
                                                        let _ = window_handle.update(cx, |_, window, cx| {
                                                            let _ = page.update(cx, |this, _cx| {
                                                                if copied {
                                                                    this.show_copy_success_toast(
                                                                        window,
                                                                        _cx,
                                                                    );
                                                                } else {
                                                                    this.open_notice_dialog(
                                                                        "复制失败，请手动复制链接。",
                                                                        window,
                                                                        _cx,
                                                                    );
                                                                }
                                                            });
                                                        });
                                                    })
                                                    .detach();
                                                },
                                            ))
                                            .child(app_icon(
                                                paths::COPY,
                                                Size::Small,
                                                cx.theme().foreground,
                                            )),
                                    )
                            })),
                    ),
                )
            });

        let access_settings_card = surface_card_for(layout, cx).p(px(16.)).child(
            v_flex()
                .w_full()
                .gap(px(4.))
                .child(
                    div()
                        .pb(px(6.))
                        .text_sm()
                        .font_semibold()
                        .text_color(cx.theme().foreground)
                        .child("访问设置"),
                )
                .child(render_web_toggle_row(
                    "web-link-enable-encryption",
                    "启用加密 (HTTPS)",
                    encryption,
                    cx,
                    |this, next, cx| {
                        this.update_link_encryption(next, cx);
                    },
                ))
                .child(div().h(px(1.)).bg(cx.theme().border.opacity(0.65)))
                .child(render_web_toggle_row(
                    "web-link-auto-accept",
                    "分享链接自动接受",
                    auto_accept,
                    cx,
                    |this, next, cx| {
                        this.update_share_link_auto_accept(next, cx);
                    },
                ))
                .child(div().h(px(1.)).bg(cx.theme().border.opacity(0.65)))
                .child(render_web_toggle_row(
                    "web-link-require-pin",
                    "访问需要 PIN",
                    require_pin,
                    cx,
                    |this, next, cx| {
                        this.update_require_pin(next, cx);
                    },
                ))
                .when(require_pin, |this| {
                    this.child(div().h(px(1.)).bg(cx.theme().border.opacity(0.65)))
                        .child(
                            h_flex()
                                .min_h(px(44.))
                                .justify_between()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .overflow_hidden()
                                        .truncate()
                                        .text_sm()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(format!("当前 PIN：{}", pin)),
                                )
                                .child(
                                    Button::new("web-link-edit-pin")
                                        .outline()
                                        .on_click(cx.listener(|this, _ev, window, cx| {
                                            this.open_pin_dialog(window, cx);
                                        }))
                                        .child("编辑"),
                                ),
                        )
                }),
        );

        let body = if two_column {
            h_flex()
                .w_full()
                .max_w(px(1020.))
                .mx_auto()
                .p(layout.page_padding)
                .items_start()
                .gap(px(20.))
                .child(div().flex_1().min_w(px(0.)).child(links_and_qr_panel))
                .child(div().w(px(360.)).flex_none().child(access_settings_card))
                .into_any_element()
        } else {
            v_flex()
                .w_full()
                .max_w(layout.content_max_width(680.))
                .mx_auto()
                .p(layout.page_padding)
                .gap(px(14.))
                .child(links_and_qr_panel)
                .child(access_settings_card)
                .into_any_element()
        };

        v_flex()
            .size_full()
            .bg(page_canvas_bg(cx))
            .child(page_header(
                "分享链接",
                back_icon_button("web-send-back", cx, |this, window, cx| {
                    if let Some(root) = &this.root {
                        let _ = root.update(cx, |this, cx| {
                            this.go_back_or_navigate(routes::HOME, cx);
                        });
                    } else {
                        NavigationRegistry::for_window(window, cx).update(cx, |navigation, cx| {
                            navigation.go_back_or_navigate(routes::HOME, cx);
                        });
                    }
                    window.refresh();
                }),
                header_icon_button(
                    "web-send-refresh-link",
                    paths::REFRESH,
                    cx,
                    |this, _window, cx| {
                        this.regenerate_share_link(cx);
                    },
                ),
                cx,
            ))
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .overflow_y_scrollbar()
                    .child(body),
            )
    }
}
