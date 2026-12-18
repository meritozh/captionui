//! Compact filter & tag [`Chip`] (`26px` height, `4px` radius, carbon-ink
//! active state, optional leading [`StatusDot`] and removable `×` affordance)
//! backed by [`nsh_base::Toggle`] and [`nsh_base::Button`].

use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::badge::{DotTone, StatusDot};
use crate::theme::theme;

/// Compact selectable or removable tag chip.
pub struct Chip {
    label: SharedString,
    selected: Option<Signal<bool>>,
    dot: Option<DotTone>,
    on_remove: Option<Rc<dyn Fn()>>,
}

impl Chip {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            selected: None,
            dot: None,
            on_remove: None,
        }
    }

    /// Bind reactive toggle state (clicking toggles active ink fill).
    pub fn selected(mut self, selected: Signal<bool>) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn dot(mut self, tone: DotTone) -> Self {
        self.dot = Some(tone);
        self
    }

    /// Show a crisp trailing `×` button that invokes `handler`.
    pub fn on_remove(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Chip {
    fn into_element(self) -> AnyElement {
        let selected = self.selected;
        let hovered = signal(false);
        let is_selected = move || selected.is_some_and(|s| s.get());

        let label_el = text(self.label.clone())
            .text_size(px(12.0))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .text_color(move || {
                let c = theme().colors;
                if is_selected() {
                    c.on_ink_action
                } else {
                    c.on_surface
                }
            });

        // Pure selectable chip without a nested remove button: delegate the
        // whole chip to `nsh_base::Toggle` (no active press flash).
        if let (Some(sig), None) = (selected, &self.on_remove) {
            let mut el = nsh_base::toggle()
                .pressed(move || sig.get())
                .accessibility_label(Some(self.label))
                .on_change(move |next: &bool| sig.set(*next))
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .h(px(26.0))
                .px(px(9.0))
                .rounded(move || theme().radii.xs)
                .border_1()
                .cursor(Cursor::Pointer)
                .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                .bg(move || {
                    let c = theme().colors;
                    match (sig.get(), hovered.get()) {
                        (true, true) => c.ink_action_hover,
                        (true, false) => c.ink_action,
                        (false, true) => c.surface_hover,
                        (false, false) => c.surface_raised,
                    }
                })
                .border_color(move || {
                    let c = theme().colors;
                    if sig.get() { c.ink_action } else { c.border }
                })
                .focus_visible(|s| {
                    s.ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                });

            if let Some(tone) = self.dot {
                el = el.child(StatusDot::new(tone));
            }
            return el.child(label_el).into_element();
        }

        let mut el = view()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .h(px(26.0))
            .px(px(9.0))
            .rounded(move || theme().radii.xs)
            .border_1()
            .bg(move || {
                let c = theme().colors;
                match (is_selected(), hovered.get()) {
                    (true, true) => c.ink_action_hover,
                    (true, false) => c.ink_action,
                    (false, true) => c.surface_hover,
                    (false, false) => c.surface_raised,
                }
            })
            .border_color(move || {
                let c = theme().colors;
                if is_selected() {
                    c.ink_action
                } else {
                    c.border
                }
            });

        if let Some(sig) = selected {
            let mut body_toggle = nsh_base::toggle()
                .pressed(move || sig.get())
                .accessibility_label(Some(self.label.clone()))
                .on_change(move |next: &bool| sig.set(*next))
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .h_full()
                .cursor(Cursor::Pointer)
                .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hovered.set(false));

            if let Some(tone) = self.dot {
                body_toggle = body_toggle.child(StatusDot::new(tone));
            }
            el = el.child(body_toggle.child(label_el));
        } else {
            if let Some(tone) = self.dot {
                el = el.child(StatusDot::new(tone));
            }
            el = el.child(label_el);
        }

        if let Some(cb) = self.on_remove {
            let remove_a11y = SharedString::from(format!("Remove {}", self.label));
            el = el.child(
                nsh_base::button()
                    .accessibility_label(Some(remove_a11y))
                    .on_press(move |_: &()| cb())
                    .w(px(16.0))
                    .h(px(16.0))
                    .rounded(px(3.0))
                    .items_center()
                    .justify_center()
                    .cursor(Cursor::Pointer)
                    .hover(|s| s.opacity(0.65))
                    .child(
                        icon(Lucide::X)
                            .size(px(11.0))
                            .text_color(move || {
                                let c = theme().colors;
                                if is_selected() {
                                    c.on_ink_action
                                } else {
                                    c.on_surface_muted
                                }
                            }),
                    ),
            );
        }

        el.into_element()
    }
}