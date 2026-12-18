//! Side [`Drawer`] backed by [`nsh_base::Sheet`] with stationary fading scrim,
//! horizontal edge slide choreography, focus trapping, and Escape / backdrop dismissal.

use std::rc::Rc;

use nsh_base::{SheetEvent, button as base_button, sheet};
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::theme;

/// Edge the [`Drawer`] slides out from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerSide {
    #[default]
    Right,
    Left,
}

fn drawer_shadows() -> [BoxShadow; 1] {
    [BoxShadow {
        offset_x: px(0.0),
        offset_y: px(0.0),
        blur: px(36.0),
        spread: px(0.0),
        color: rgba(0x1415182E).to_packed(),
        inset: false,
    }]
}

/// Docked side panel overlay with repeatable body/footer builders.
pub struct Drawer {
    open: Signal<bool>,
    side: DrawerSide,
    width: f32,
    eyebrow: Option<SharedString>,
    title: SharedString,
    description: Option<SharedString>,
    body: Vec<Rc<dyn Fn() -> AnyElement>>,
    footer: Vec<Rc<dyn Fn() -> AnyElement>>,
}

impl Drawer {
    pub fn new(open: Signal<bool>, title: impl Into<SharedString>) -> Self {
        Self {
            open,
            side: DrawerSide::Right,
            width: 380.0,
            eyebrow: None,
            title: title.into(),
            description: None,
            body: Vec::new(),
            footer: Vec::new(),
        }
    }

    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn child<E: IntoElement>(mut self, builder: impl Fn() -> E + 'static) -> Self {
        self.body.push(Rc::new(move || builder().into_element()));
        self
    }

    pub fn footer_action<E: IntoElement>(mut self, builder: impl Fn() -> E + 'static) -> Self {
        self.footer.push(Rc::new(move || builder().into_element()));
        self
    }
}

impl IntoElement for Drawer {
    fn into_element(self) -> AnyElement {
        let open = self.open;
        let side = self.side;
        let width = self.width;
        let title_a11y = self.title.clone();

        let mut head_copy = view().flex_col().gap(px(4.0));
        if let Some(eyebrow) = self.eyebrow {
            head_copy = head_copy.child(
                text(eyebrow)
                    .text_size(px(10.0))
                    .font_family(move || theme().typography.font_mono)
                    .letter_spacing(px(1.1))
                    .text_color(move || theme().colors.on_surface_muted),
            );
        }
        head_copy = head_copy.child(
            text(self.title)
                .text_size(px(18.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().colors.on_surface),
        );
        if let Some(description) = self.description {
            head_copy = head_copy.child(
                text(description)
                    .text_size(px(13.0))
                    .text_color(move || theme().colors.on_surface_secondary),
            );
        }

        let close_btn = base_button()
            .accessibility_label(Some(SharedString::new_static("Close drawer")))
            .on_press(move || open.set(false))
            .w(px(28.0))
            .h(px(28.0))
            .rounded(move || theme().radii.xs)
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .hover(|s| s.bg(move || theme().colors.surface_hover))
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            })
            .child(
                icon(Lucide::X)
                    .size(px(14.0))
                    .text_color(move || theme().colors.on_surface_muted),
            );

        let header = view()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .p(px(24.0))
            .border_b_1()
            .border_color(move || theme().colors.border)
            .child(head_copy)
            .child(close_btn);

        let mut content_col = view().flex_col().p(px(24.0)).gap(px(16.0));
        for build in &self.body {
            content_col = content_col.child(build());
        }

        let body_stack = view()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .child(header)
            .child(scroll().flex_1().child(content_col));

        let placement = match side {
            DrawerSide::Right => Placement::Right,
            DrawerSide::Left => Placement::Left,
        };

        let mut el = sheet()
            .open(move || Some(open.get()))
            .on_open_change(move |ev: &SheetEvent| {
                if let SheetEvent::OpenChange(next, _) = *ev {
                    open.set(next);
                }
            })
            .side(placement)
            .accessibility_label(Some(title_a11y))
            .backdrop_style(|s| s.bg(AdaptiveColor::new(rgba(0x1415183D), rgba(0x000000A6))))
            .popup_style(move |s| {
                let s = s
                    .flex_col()
                    .w(px(width))
                    .h_full()
                    .bg(move || theme().colors.surface_raised)
                    .shadow(drawer_shadows())
                    .border_color(move || theme().colors.border);
                match side {
                    DrawerSide::Right => s.border_l_1(),
                    DrawerSide::Left => s.border_r_1(),
                }
            })
            .child(body_stack);

        if !self.footer.is_empty() {
            let mut foot = view()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(8.0));
            for build in &self.footer {
                foot = foot.child(build());
            }
            el = el.footer(foot).footer_style(|s| {
                s.flex_row()
                    .items_center()
                    .justify_end()
                    .px(px(24.0))
                    .py(px(16.0))
                    .border_t_1()
                    .border_color(move || theme().colors.border)
            });
        }

        el.into_element()
    }
}