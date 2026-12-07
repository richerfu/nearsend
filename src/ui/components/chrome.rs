//! Shared shadcn-inspired multi-device chrome: headers, icon buttons, cards, and bars.

use crate::ui::icons::{app_icon, paths};
use crate::ui::responsive::ResponsiveLayout;
use crate::ui::theme::{radius, sizing, spacing};
use gpui::{
    div, prelude::*, px, AnyElement, App, ClickEvent, Context, ElementId, Hsla, IntoElement,
    Pixels, SharedString, Window,
};
use gpui_component::{
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex, v_flex, ActiveTheme as _, Selectable, Size, StyledExt as _,
};

/// Shared subtle canvas surface behind elevated white/dark cards.
/// Preserves pure-black OLED backgrounds in dark mode.
pub fn page_canvas_bg(cx: &App) -> Hsla {
    if cx.theme().is_dark() && cx.theme().background.l <= 0.01 {
        cx.theme().background
    } else {
        cx.theme().muted.opacity(0.62)
    }
}

/// Dialog title that reserves space for the absolute close icon.
///
/// gpui-component places the close button at the top-right of the dialog;
/// without extra padding a long title paints underneath it.
pub fn dialog_title(title: impl Into<SharedString>) -> impl IntoElement {
    div()
        .w_full()
        .min_w(px(0.))
        .pr(px(32.))
        .line_height(px(22.))
        .child(
            div()
                .w_full()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_normal()
                .child(title.into()),
        )
}

pub fn page_header(
    title: impl Into<SharedString>,
    back: impl IntoElement,
    trailing: impl IntoElement,
    cx: &App,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .h(sizing::HEADER_HEIGHT)
        .flex_none()
        .px(spacing::PAGE)
        .items_center()
        .gap(px(6.))
        .bg(cx.theme().background)
        .border_b_1()
        .border_color(cx.theme().border.opacity(0.75))
        .child(back)
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .truncate()
                .text_lg()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .child(title.into()),
        )
        .child(trailing)
}

/// Consistent top toolbar for primary home tabs across phone, tablet, and 2-in-1.
pub fn tab_header(
    title: impl Into<SharedString>,
    meta: Option<AnyElement>,
    trailing: impl IntoElement,
    layout: ResponsiveLayout,
    cx: &App,
) -> impl IntoElement {
    let title_el = if layout.is_pointer_desktop() {
        div()
            .text_base()
            .font_semibold()
            .text_color(cx.theme().foreground)
            .truncate()
            .child(title.into())
    } else {
        div()
            .text_lg()
            .font_semibold()
            .text_color(cx.theme().foreground)
            .truncate()
            .child(title.into())
    };

    h_flex()
        .w_full()
        .h(layout.header_height())
        .flex_none()
        .px(layout.page_padding)
        .items_center()
        .justify_between()
        .gap(px(12.))
        .bg(cx.theme().background)
        .border_b_1()
        .border_color(cx.theme().border.opacity(0.75))
        .child(
            h_flex()
                .flex_1()
                .min_w(px(0.))
                .items_center()
                .gap(px(10.))
                .child(title_el)
                .when_some(meta, |this, badge| this.child(badge)),
        )
        .child(trailing)
}

/// Full-width bottom action bar with constrained inner controls on wide viewports.
pub fn bottom_action_bar(
    max_width: Pixels,
    padding: Pixels,
    cx: &App,
    child: impl IntoElement,
) -> impl IntoElement {
    div()
        .w_full()
        .flex_none()
        .bg(cx.theme().background)
        .border_t_1()
        .border_color(cx.theme().border.opacity(0.75))
        .child(
            div()
                .w_full()
                .max_w(max_width)
                .mx_auto()
                .px(padding)
                .py(px(12.))
                .child(child),
        )
}

pub fn back_icon_button<V: 'static>(
    id: impl Into<ElementId>,
    cx: &mut Context<V>,
    on_back: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> impl IntoElement {
    let hover = cx.theme().muted;
    Button::new(id)
        .ghost()
        .custom(
            ButtonCustomVariant::new(cx)
                .color(cx.theme().transparent)
                .foreground(cx.theme().foreground)
                .hover(hover)
                .active(hover),
        )
        .h(sizing::ICON_BUTTON)
        .w(sizing::ICON_BUTTON)
        .p(px(0.))
        .rounded_full()
        .child(app_icon(
            paths::ARROW_LEFT,
            Size::Small,
            cx.theme().foreground,
        ))
        .on_click(cx.listener(move |this, _event, window, cx| on_back(this, window, cx)))
}

pub fn header_icon_button<V: 'static>(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    cx: &mut Context<V>,
    on_click: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> impl IntoElement {
    let hover = cx.theme().muted;
    Button::new(id)
        .ghost()
        .custom(
            ButtonCustomVariant::new(cx)
                .color(cx.theme().transparent)
                .foreground(cx.theme().foreground)
                .hover(hover)
                .active(hover),
        )
        .h(sizing::ICON_BUTTON)
        .w(sizing::ICON_BUTTON)
        .p(px(0.))
        .rounded_full()
        .child(app_icon(icon_path, Size::Small, cx.theme().foreground))
        .on_click(cx.listener(move |this, _event, window, cx| on_click(this, window, cx)))
}

/// Circular muted icon button used on Receive / Send toolbars.
pub fn circle_icon_button<V: 'static>(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    cx: &mut Context<V>,
    on_click: impl Fn(&mut V, &ClickEvent, &mut Window, &mut Context<V>) + 'static,
) -> impl IntoElement {
    let size = sizing::ICON_BUTTON;
    let hover_bg = cx.theme().secondary;
    div()
        .id(id)
        .w(size)
        .h(size)
        .rounded_full()
        .overflow_hidden()
        .bg(cx.theme().muted)
        .hover(move |style| style.bg(hover_bg))
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .cursor_pointer()
        .child(app_icon(icon_path, Size::Small, cx.theme().foreground))
        .on_click(cx.listener(on_click))
}

pub fn circle_icon_slot(icon_el: impl IntoElement, cx: &App) -> impl IntoElement {
    let hover_bg = cx.theme().secondary;
    div()
        .w(sizing::ICON_BUTTON)
        .h(sizing::ICON_BUTTON)
        .rounded_full()
        .overflow_hidden()
        .bg(cx.theme().muted)
        .hover(move |style| style.bg(hover_bg))
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .child(icon_el)
}

/// Compact pill button for wide-screen toolbars (icon + text label).
pub fn toolbar_pill_button<V: 'static>(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    label: impl Into<SharedString>,
    layout: ResponsiveLayout,
    cx: &mut Context<V>,
    on_click: impl Fn(&mut V, &ClickEvent, &mut Window, &mut Context<V>) + 'static,
) -> impl IntoElement {
    let height = if layout.is_pointer_desktop() {
        px(32.)
    } else {
        px(36.)
    };
    let hover_bg = cx.theme().muted;
    h_flex()
        .id(id)
        .h(height)
        .px(px(12.))
        .gap(px(6.))
        .items_center()
        .justify_center()
        .rounded(radius::SM)
        .border_1()
        .border_color(cx.theme().border.opacity(0.85))
        .bg(cx.theme().background)
        .hover(move |style| style.bg(hover_bg))
        .cursor_pointer()
        .flex_none()
        .on_click(cx.listener(on_click))
        .child(app_icon(icon_path, Size::XSmall, cx.theme().foreground))
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(cx.theme().foreground)
                .child(label.into()),
        )
}

/// Circular muted icon used as a [`gpui_component::popover::Popover`] trigger.
///
/// `Popover::trigger` requires [`Selectable`]. Wrapping the same circle in
/// `Button` is wrong: a Button with children is laid out as a Medium text
/// button (`h_8` + horizontal padding, 12px radius), which crushes the 40/44px
/// circle used by the sibling toolbar icons.
#[derive(IntoElement)]
pub struct CircleIconTrigger {
    id: ElementId,
    size: Pixels,
    selected: bool,
    bg: Hsla,
    hover_bg: Hsla,
    icon: AnyElement,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl CircleIconTrigger {
    pub fn new(id: impl Into<ElementId>, icon_el: impl IntoElement, cx: &App) -> Self {
        Self {
            id: id.into(),
            size: sizing::ICON_BUTTON,
            selected: false,
            bg: cx.theme().muted,
            hover_bg: cx.theme().secondary,
            icon: icon_el.into_any_element(),
            on_click: None,
        }
    }

    pub fn from_path(id: impl Into<ElementId>, icon_path: &'static str, cx: &App) -> Self {
        Self::new(
            id,
            app_icon(icon_path, Size::Small, cx.theme().foreground),
            cx,
        )
    }

    #[allow(dead_code)]
    pub fn touch(mut self) -> Self {
        self.size = sizing::TOUCH;
        self
    }

    /// Own pointer activation on a completed click instead of allowing the
    /// enclosing popover to toggle on each mouse-down event.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl Selectable for CircleIconTrigger {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl gpui::RenderOnce for CircleIconTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let hover_bg = self.hover_bg;
        div()
            .id(self.id)
            .w(self.size)
            .h(self.size)
            .flex_none()
            .rounded_full()
            .overflow_hidden()
            .bg(self.bg)
            .hover(move |style| style.bg(hover_bg))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(self.selected, |this| this.opacity(0.88))
            .when_some(self.on_click, |this, on_click| {
                this.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(move |event, window, cx| {
                    on_click(event, window, cx);
                    cx.stop_propagation();
                })
            })
            .child(self.icon)
    }
}

pub fn surface_card(cx: &App) -> gpui::Div {
    div()
        .w_full()
        .rounded(radius::LG)
        .border_1()
        .border_color(cx.theme().border.opacity(0.82))
        .bg(cx.theme().background)
}

pub fn surface_card_for(layout: ResponsiveLayout, cx: &App) -> gpui::Div {
    div()
        .w_full()
        .rounded(layout.card_radius())
        .border_1()
        .border_color(cx.theme().border.opacity(0.82))
        .bg(cx.theme().background)
}

/// Content-type tile used in add-file dialogs.
pub fn content_picker_tile(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    label: impl Into<SharedString>,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let fg = cx.theme().foreground;
    let fill = cx.theme().muted.opacity(0.75);
    let hover_fill = cx.theme().secondary.opacity(0.75);
    let label = label.into();
    div()
        .id(id)
        .flex_1()
        .min_w(px(0.))
        .h(px(76.))
        .rounded(radius::MD)
        .border_1()
        .border_color(cx.theme().border.opacity(0.8))
        .bg(fill)
        .hover(move |style| style.bg(hover_fill))
        .cursor_pointer()
        .on_click(on_click)
        .child(
            v_flex()
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .child(
                    div()
                        .w(px(32.))
                        .h(px(32.))
                        .rounded(radius::SM)
                        .bg(cx.theme().background)
                        .border_1()
                        .border_color(cx.theme().border.opacity(0.6))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(app_icon(icon_path, Size::Small, fg)),
                )
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_center()
                        .text_color(fg)
                        .child(label),
                ),
        )
        .into_any_element()
}

/// 2-column wrap for add-content tiles.
pub fn content_picker_grid(tiles: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    let tiles: Vec<AnyElement> = tiles.into_iter().collect();
    let mut rows = v_flex().w_full().gap(px(8.));
    let mut row = h_flex().w_full().gap(px(8.));
    let mut count = 0usize;
    for tile in tiles {
        row = row.child(tile);
        count += 1;
        if count % 2 == 0 {
            rows = rows.child(row);
            row = h_flex().w_full().gap(px(8.));
        }
    }
    if count % 2 == 1 {
        rows = rows.child(row);
    }
    rows.into_any_element()
}

#[allow(dead_code)]
pub fn muted_card(cx: &App) -> gpui::Div {
    surface_card(cx)
}

pub fn section_title(title: impl Into<SharedString>, cx: &App) -> impl IntoElement {
    div()
        .px(px(2.))
        .text_sm()
        .font_semibold()
        .text_color(cx.theme().muted_foreground)
        .child(title.into())
}

pub fn empty_state(icon_path: &'static str, title: &str, detail: &str, cx: &App) -> AnyElement {
    v_flex()
        .w_full()
        .items_center()
        .justify_center()
        .gap(spacing::SM)
        .py(px(48.))
        .px(spacing::PAGE)
        .child(
            div()
                .w(px(56.))
                .h(px(56.))
                .rounded_full()
                .bg(cx.theme().muted)
                .flex()
                .items_center()
                .justify_center()
                .child(app_icon(
                    icon_path,
                    Size::Large,
                    cx.theme().muted_foreground,
                )),
        )
        .child(
            div()
                .text_base()
                .font_semibold()
                .text_color(cx.theme().foreground)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_sm()
                .text_center()
                .text_color(cx.theme().muted_foreground)
                .child(detail.to_string()),
        )
        .into_any_element()
}
