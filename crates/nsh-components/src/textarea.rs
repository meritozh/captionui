//! Multi-line [`TextArea`] matching [`crate::input::TextInput`]'s `6px` radius,
//! 1px control border, soft 3px focus halo, and validation states.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::theme::theme;

/// Multi-line text input styled with NSH Monograph tokens.
pub struct TextArea {
    value: Signal<String>,
    label: Option<SharedString>,
    placeholder: SharedString,
    error: Option<SharedString>,
    min_height: f32,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(String)>>,
}

impl TextArea {
    pub fn new(value: Signal<String>) -> Self {
        Self {
            value,
            label: None,
            placeholder: SharedString::new_static(""),
            error: None,
            min_height: 88.0,
            disabled: false,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(String) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for TextArea {
    fn into_element(self) -> AnyElement {
        let value = self.value;
        let has_error = self.error.is_some();
        let disabled = self.disabled;
        let on_change = self.on_change;

        let mut outer = view().flex_col().gap(px(6.0)).w_full();

        if let Some(label) = self.label {
            outer = outer.child(
                text(label)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().colors.on_surface),
            );
        }

        let mut frame = view()
            .w_full()
            .min_h(px(self.min_height))
            .p(px(12.0))
            .rounded(move || theme().radii.sm)
            .border_1()
            .transition_colors()
            .duration(move || theme().motion.state_change_ms)
            .bg(move || {
                let c = theme().colors;
                if disabled || dark() {
                    c.surface_sunken
                } else {
                    c.surface_raised
                }
            })
            .border_color(move || {
                let c = theme().colors;
                if disabled {
                    c.border_subtle
                } else if has_error {
                    c.error
                } else {
                    c.border_control
                }
            });

        if !disabled {
            frame = frame.focus_within(move |s| {
                s.border_color(move || {
                    let c = theme().colors;
                    if has_error { c.error } else { c.accent_text }
                })
                .ring(px(3.0))
                .ring_color(move || {
                    let c = theme().colors;
                    if has_error {
                        c.error_halo
                    } else {
                        c.accent_halo
                    }
                })
            });
        }

        let native = nsh_base::input()
            .w_full()
            .min_h(px((self.min_height - 24.0).max(40.0)))
            .multiline(true)
            .value(move || value.get())
            .placeholder(self.placeholder.to_string())
            .readonly(disabled)
            .text_size(px(13.0))
            .text_color(move || {
                let c = theme().colors;
                if disabled {
                    c.on_surface_muted
                } else if has_error {
                    c.error
                } else {
                    c.on_surface
                }
            })
            .placeholder_color(move || {
                let c = theme().colors.on_surface_muted;
                if dark() { c.dark } else { c.light }
            })
            .caret_color(move || {
                let c = theme().colors.accent_text;
                if dark() { c.dark } else { c.light }
            })
            .on_change(move |next: &str| {
                if !disabled {
                    value.set(next.to_owned());
                    if let Some(cb) = &on_change {
                        cb(next.to_owned());
                    }
                }
            });

        outer = outer.child(frame.child(native));

        if let Some(err) = self.error {
            outer = outer.child(
                text(err)
                    .text_size(px(12.0))
                    .text_color(move || theme().colors.error),
            );
        }

        outer.into_element()
    }
}