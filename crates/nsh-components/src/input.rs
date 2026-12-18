//! Precision single-line [`TextInput`] with 6px radius, 36px height, soft 3px
//! focus halo, and explicit error/disabled states.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::feedback::Kbd;
use crate::theme::theme;

/// A styled native NSH text input bound to a reactive [`Signal<String>`].
pub struct TextInput {
    value: Signal<String>,
    label: Option<SharedString>,
    placeholder: SharedString,
    trailing_hint: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(String)>>,
}

impl TextInput {
    pub fn new(value: Signal<String>) -> Self {
        Self {
            value,
            label: None,
            placeholder: SharedString::new_static(""),
            trailing_hint: None,
            error: None,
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

    pub fn trailing_hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.trailing_hint = Some(hint.into());
        self
    }

    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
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

impl IntoElement for TextInput {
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

        let mut field = view()
            .flex_row()
            .items_center()
            .w_full()
            .h(px(36.0))
            .px(px(12.0))
            .gap(px(8.0))
            .rounded(move || theme().radii.sm)
            .border_1()
            .transition_colors()
            .duration(move || theme().motion.state_change_ms)
            .bg(move || {
                let c = theme().colors;
                if disabled {
                    c.surface_sunken
                } else if dark() {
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
            field = field.focus_within(move |s| {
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

        let native_input = nsh_base::input()
            .flex_1()
            .h_full()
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

        field = field.child(native_input);

        if let Some(hint) = self.trailing_hint {
            field = field.child(Kbd::new(hint));
        }

        outer = outer.child(field);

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