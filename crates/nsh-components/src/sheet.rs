//! Edge-docked [`Sheet`] backed by [`nsh_base::Sheet`] with stationary fading
//! scrim, horizontal or bottom slide choreography, optional detents & grabber,
//! focus trapping, and Escape / backdrop dismissal.

use std::rc::Rc;

use nsh_base::{SheetDetent, SheetEvent, button as base_button, sheet};
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::{Theme, theme};

/// Edge the [`Sheet`] slides out from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SheetSide {
    #[default]
    Right,
    Left,
    Bottom,
}

/// Docked edge panel overlay backed by [`nsh_base::Sheet`].
pub struct Sheet {
    open: Signal<bool>,
    side: SheetSide,
    width: f32,
    detents: Vec<SheetDetent>,
    grabber: bool,
    close_on_swipe: bool,
    eyebrow: Option<SharedString>,
    title: SharedString,
    description: Option<SharedString>,
    body: Vec<Rc<dyn Fn() -> AnyElement>>,
    footer: Vec<Rc<dyn Fn() -> AnyElement>>,
}

impl Sheet {
    pub fn new(open: Signal<bool>, title: impl Into<SharedString>) -> Self {
        Self {
            open,
            side: SheetSide::Right,
            width: 380.0,
            detents: Vec::new(),
            grabber: false,
            close_on_swipe: true,
            eyebrow: None,
            title: title.into(),
            description: None,
            body: Vec::new(),
            footer: Vec::new(),
        }
    }

    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn detents(mut self, detents: Vec<SheetDetent>) -> Self {
        self.detents = detents;
        self
    }

    pub fn grabber(mut self, grabber: bool) -> Self {
        self.grabber = grabber;
        self
    }

    pub fn close_on_swipe(mut self, allow: bool) -> Self {
        self.close_on_swipe = allow;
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

    pub fn footer<E: IntoElement>(mut self, builder: impl Fn() -> E + 'static) -> Self {
        self.footer.push(Rc::new(move || builder().into_element()));
        self
    }
}

impl IntoElement for Sheet {
    fn into_element(self) -> AnyElement {
        let open = self.open;
        let side = self.side;
        let width = self.width;
        let placement = match side {
            SheetSide::Left => Placement::Left,
            SheetSide::Right => Placement::Right,
            SheetSide::Bottom => Placement::Bottom,
        };
        let show_grabber = self.grabber || side == SheetSide::Bottom;

        let mut header_left = view().flex_col().gap(px(4.0));
        if let Some(eyebrow) = self.eyebrow {
            header_left = header_left.child(
                text(eyebrow)
                    .text_size(px(10.0))
                    .font_family(move || theme().typography.font_mono)
                    .letter_spacing(px(1.1))
                    .text_color(move || theme().colors.on_surface_muted),
            );
        }
        header_left = header_left.child(
            text(self.title)
                .text_size(px(16.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().colors.on_surface),
        );
        if let Some(desc) = self.description {
            header_left = header_left.child(
                text(desc)
                    .text_size(px(12.5))
                    .line_height(px(19.0))
                    .text_color(move || theme().colors.on_surface_secondary),
            );
        }

        let close_btn = base_button()
            .accessibility_label(Some("关闭面板".into()))
            .on_press(move || open.set(false))
            .w(px(28.0))
            .h(px(28.0))
            .items_center()
            .justify_center()
            .rounded(move || theme().radii.sm)
            .cursor(Cursor::Pointer)
            .hover(|s| s.bg(move || theme().colors.surface_hover))
            .focus_visible(|s| {
                s.border_1()
                    .border_color(move || theme().colors.accent_text)
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            })
            .child(
                icon(Lucide::X)
                    .size(px(14.0))
                    .text_color(move || theme().colors.on_surface_secondary),
            );

        let header = view()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .px(px(22.0))
            .py(px(18.0))
            .border_b_1()
            .border_color(move || theme().colors.border_subtle)
            .child(header_left)
            .child(close_btn);

        let mut body_col = view().flex_col().gap(px(16.0)).p(px(22.0));
        for b in self.body {
            body_col = body_col.child(b());
        }

        let mut panel_inner = view()
            .flex_col()
            .w_full()
            .h_full()
            .child(header)
            .child(scroll().flex_1().child(body_col));

        if !self.footer.is_empty() {
            let mut footer_row = view()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(px(8.0))
                .px(px(22.0))
                .py(px(14.0))
                .border_t_1()
                .border_color(move || theme().colors.border_subtle);
            for f in self.footer {
                footer_row = footer_row.child(f());
            }
            panel_inner = panel_inner.child(footer_row);
        }

        let mut el = sheet()
            .open(move || Some(open.get()))
            .side(placement)
            .close_on_swipe(self.close_on_swipe)
            .grabber(show_grabber)
            .grabber_style(|s| {
                s.w_full()
                    .pt(px(10.0))
                    .pb(px(4.0))
                    .items_center()
                    .justify_center()
            })
            .grabber_content(
                view()
                    .w(px(36.0))
                    .h(px(4.0))
                    .rounded(px(9999.0))
                    .bg(move || theme().colors.border_control),
            )
            .on_open_change(move |ev: &SheetEvent| {
                if let SheetEvent::OpenChange(next, _) = *ev {
                    open.set(next);
                }
            })
            .backdrop_style(|s| s.bg(Theme::scrim()))
            .popup_style(move |s| {
                let base = s
                    .flex_col()
                    .bg(move || theme().colors.surface_raised)
                    .shadow(Theme::sheet_shadows());
                match side {
                    SheetSide::Left => base
                        .w(px(width))
                        .h_full()
                        .border_r_1()
                        .border_color(move || theme().colors.border),
                    SheetSide::Right => base
                        .w(px(width))
                        .h_full()
                        .border_l_1()
                        .border_color(move || theme().colors.border),
                    SheetSide::Bottom => base
                        .w_full()
                        .max_h(px(560.0))
                        .rounded_t(move || theme().radii.xl)
                        .border_t_1()
                        .border_color(move || theme().colors.border),
                }
            })
            .child(panel_inner);

        if !self.detents.is_empty() {
            el = el.detents(self.detents);
        }

        el.into_element()
    }
}