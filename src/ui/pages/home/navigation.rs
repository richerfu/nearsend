//! Bottom and sidebar navigation rendering for the home page.

use super::*;
use crate::ui::components::logo::Logo;
use crate::ui::icons::{app_icon, paths};
use crate::ui::responsive::ResponsiveLayout;
use crate::ui::theme::{radius, sizing};

impl HomePage {
    pub(super) fn navigate_to(&self, pathname: &str, cx: &mut Context<Self>) {
        self.navigation.update(cx, |navigation, cx| {
            navigation.navigate_to(pathname, cx);
        });
    }

    pub(super) fn render_bottom_nav(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let items: [(TabType, &'static str, &'static str); 3] = [
            (TabType::Receive, "接收", paths::WIFI),
            (TabType::Send, "发送", paths::SEND),
            (TabType::Settings, "设置", paths::SETTINGS),
        ];

        h_flex()
            .w_full()
            .flex_none()
            .items_center()
            .bg(cx.theme().background)
            .border_t_1()
            .border_color(cx.theme().border.opacity(0.75))
            .children(items.iter().map(|(tab, label, icon_path)| {
                div()
                    .flex_1()
                    .child(self.render_bottom_nav_item(*tab, label, *icon_path, cx))
            }))
            .into_any_element()
    }

    pub(super) fn render_side_nav(
        &mut self,
        layout: ResponsiveLayout,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let items: [(TabType, &'static str, &'static str); 3] = [
            (TabType::Receive, "接收", paths::WIFI),
            (TabType::Send, "发送", paths::SEND),
            (TabType::Settings, "设置", paths::SETTINGS),
        ];
        let server_running = self.receive_state.server_running;
        let visual_id = self
            .receive_state
            .server_ips
            .first()
            .and_then(|ip| ip.rsplit('.').next())
            .filter(|segment| !segment.is_empty())
            .map(|segment| format!("#{segment}"));
        let status_color = if server_running {
            cx.theme().primary
        } else {
            cx.theme().muted_foreground
        };
        let is_pc = layout.is_pointer_desktop();
        let collapsed = layout.sidebar_collapsed;
        let toggle_hover_bg = cx.theme().muted;
        let toggle_button = div()
            .id("sidebar-toggle-collapse")
            .w(px(28.))
            .h(px(28.))
            .rounded(px(7.))
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .cursor_pointer()
            .hover(move |style| style.bg(toggle_hover_bg))
            .on_click(cx.listener(|this, _event, _window, cx| {
                this.sidebar_collapsed = !this.sidebar_collapsed;
                cx.notify();
            }))
            .child(app_icon(
                paths::PANEL_LEFT,
                gpui_component::Size::Small,
                cx.theme().muted_foreground,
            ));

        v_flex()
            .w(layout.sidebar_width())
            .h_full()
            .flex_none()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().sidebar_border.opacity(0.85))
            .child(if collapsed {
                h_flex()
                    .w_full()
                    .h(layout.header_height())
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .border_b_1()
                    .border_color(cx.theme().sidebar_border.opacity(0.65))
                    .child(toggle_button)
                    .into_any_element()
            } else {
                h_flex()
                    .w_full()
                    .h(layout.header_height())
                    .flex_none()
                    .px(px(14.))
                    .items_center()
                    .gap(px(10.))
                    .border_b_1()
                    .border_color(cx.theme().sidebar_border.opacity(0.65))
                    .child(Logo::new().size(if is_pc { 24. } else { 26. }))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .text_base()
                            .font_semibold()
                            .text_color(cx.theme().sidebar_foreground)
                            .child("NearSend"),
                    )
                    .child(toggle_button)
                    .into_any_element()
            })
            .child(
                v_flex()
                    .flex_1()
                    .w_full()
                    .p(px(10.))
                    .gap(px(4.))
                    .when(collapsed, |this| this.items_center())
                    .children(items.iter().map(|(tab, label, icon_path)| {
                        self.render_side_nav_item(*tab, label, *icon_path, layout, cx)
                    })),
            )
            .child(if collapsed {
                h_flex()
                    .w_full()
                    .flex_none()
                    .py(px(13.))
                    .items_center()
                    .justify_center()
                    .border_t_1()
                    .border_color(cx.theme().sidebar_border.opacity(0.75))
                    .child(
                        div()
                            .w(px(8.))
                            .h(px(8.))
                            .rounded_full()
                            .flex_none()
                            .bg(status_color),
                    )
                    .into_any_element()
            } else {
                h_flex()
                    .w_full()
                    .flex_none()
                    .px(px(14.))
                    .py(px(11.))
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .border_t_1()
                    .border_color(cx.theme().sidebar_border.opacity(0.75))
                    .child(
                        h_flex()
                            .min_w(px(0.))
                            .items_center()
                            .gap(px(7.))
                            .child(
                                div()
                                    .w(px(7.))
                                    .h(px(7.))
                                    .rounded_full()
                                    .flex_none()
                                    .bg(status_color),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_xs()
                                    .font_medium()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(if server_running {
                                        "正在接收"
                                    } else {
                                        "已暂停"
                                    }),
                            ),
                    )
                    .when_some(
                        if server_running { visual_id } else { None },
                        |this, tag| {
                            this.child(
                                div()
                                    .flex_none()
                                    .px(px(7.))
                                    .py(px(2.))
                                    .rounded(radius::FULL)
                                    .bg(cx.theme().primary.opacity(0.12))
                                    .text_xs()
                                    .font_medium()
                                    .text_color(cx.theme().primary)
                                    .child(tag),
                            )
                        },
                    )
                    .into_any_element()
            })
            .into_any_element()
    }

    fn render_side_nav_item(
        &mut self,
        tab: TabType,
        label: &'static str,
        icon_path: &'static str,
        layout: ResponsiveLayout,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.current_tab == tab;
        let is_pc = layout.is_pointer_desktop();
        let collapsed = layout.sidebar_collapsed;
        let selected_count = if tab == TabType::Send {
            self.send_state.selected_files.len()
        } else {
            0
        };
        let icon_color = if selected {
            cx.theme().primary
        } else {
            cx.theme().muted_foreground
        };
        let label_color = if selected {
            cx.theme().foreground
        } else {
            cx.theme().muted_foreground
        };
        let hover_bg = cx.theme().muted.opacity(0.85);
        let row_height = if is_pc { px(36.) } else { px(42.) };
        let row_radius = if is_pc { px(8.) } else { px(10.) };

        if collapsed {
            return div()
                .id(format!("sidebar-tab-{tab:?}"))
                .relative()
                .w(px(42.))
                .h(row_height)
                .flex()
                .items_center()
                .justify_center()
                .rounded(row_radius)
                .border_1()
                .border_color(if selected {
                    cx.theme().border.opacity(0.9)
                } else {
                    cx.theme().transparent
                })
                .cursor_pointer()
                .when(selected, |this| {
                    this.bg(cx.theme().background)
                        .shadow(vec![gpui_component::box_shadow(
                            px(0.),
                            px(1.),
                            px(2.),
                            px(0.),
                            gpui::hsla(0.0, 0.0, 0.0, 0.05),
                        )])
                })
                .when(!selected, |this| {
                    this.hover(move |style| style.bg(hover_bg))
                })
                .on_click(cx.listener(move |this, _event, _window, cx| {
                    this.current_tab = tab;
                    cx.notify();
                }))
                .child(app_icon(icon_path, gpui_component::Size::Small, icon_color))
                .when(selected_count > 0, |this| {
                    this.child(
                        div()
                            .absolute()
                            .top(px(5.))
                            .right(px(6.))
                            .w(px(7.))
                            .h(px(7.))
                            .rounded_full()
                            .bg(cx.theme().primary),
                    )
                })
                .into_any_element();
        }

        h_flex()
            .id(format!("sidebar-tab-{tab:?}"))
            .w_full()
            .h(row_height)
            .px(px(11.))
            .gap(px(10.))
            .items_center()
            .rounded(row_radius)
            .border_1()
            .border_color(if selected {
                cx.theme().border.opacity(0.9)
            } else {
                cx.theme().transparent
            })
            .cursor_pointer()
            .text_color(label_color)
            .when(selected, |this| {
                this.bg(cx.theme().background)
                    .shadow(vec![gpui_component::box_shadow(
                        px(0.),
                        px(1.),
                        px(2.),
                        px(0.),
                        gpui::hsla(0.0, 0.0, 0.0, 0.05),
                    )])
                    .font_semibold()
            })
            .when(!selected, |this| {
                this.hover(move |style| style.bg(hover_bg))
            })
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.current_tab = tab;
                cx.notify();
            }))
            .child(app_icon(icon_path, gpui_component::Size::Small, icon_color))
            .child(div().flex_1().min_w(px(0.)).text_sm().child(label))
            .when(selected_count > 0, |this| {
                this.child(
                    div()
                        .flex_none()
                        .px(px(6.))
                        .py(px(1.))
                        .rounded(radius::FULL)
                        .bg(cx.theme().primary.opacity(0.14))
                        .text_xs()
                        .font_semibold()
                        .text_color(cx.theme().primary)
                        .child(selected_count.to_string()),
                )
            })
            .into_any_element()
    }

    fn render_bottom_nav_item(
        &mut self,
        tab: TabType,
        label: &'static str,
        icon_path: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.current_tab == tab;
        let has_selected_files = tab == TabType::Send && !self.send_state.selected_files.is_empty();
        let tab_id = format!("tab-{:?}", tab);
        let text_color = if selected {
            cx.theme().primary
        } else {
            cx.theme().muted_foreground
        };
        let icon_el = app_icon(icon_path, gpui_component::Size::Small, text_color);

        div()
            .id(tab_id)
            .w_full()
            .h(sizing::TAB_BAR_HEIGHT)
            .py(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.current_tab = tab;
                cx.notify();
            }))
            .child(
                v_flex()
                    .items_center()
                    .gap(px(3.))
                    .text_color(text_color)
                    .child(
                        div()
                            .relative()
                            .w(px(52.))
                            .h(px(28.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(selected, |this| this.bg(cx.theme().primary.opacity(0.14)))
                            .child(icon_el)
                            .when(has_selected_files, |this| {
                                this.child(
                                    div()
                                        .absolute()
                                        .top(px(3.))
                                        .right(px(10.))
                                        .w(px(7.))
                                        .h(px(7.))
                                        .rounded_full()
                                        .bg(cx.theme().primary),
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .when(selected, |this| this.font_semibold())
                            .child(label),
                    ),
            )
            .into_any_element()
    }
}
