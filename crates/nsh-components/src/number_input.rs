//! Precision numeric stepper [`NumberInput`] backed by [`nsh_base::NumberInput`]
//! (`36px` height, `6px` radius, tabular monospace value, keyboard spinbutton
//! support, and integrated `− / +` hairline steppers).

use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::theme;

/// Tabular numeric stepper bound to `Signal<f64>`.
pub struct NumberInput {
    value: Signal<f64>,
    min: f64,
    max: f64,
    step: f64,
    label: Option<SharedString>,
    unit: SharedString,
    disabled: bool,
}

impl NumberInput {
    pub fn new(value: Signal<f64>) -> Self {
        Self {
            value,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            label: None,
            unit: SharedString::new_static(""),
            disabled: false,
        }
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl IntoElement for NumberInput {
    fn into_element(self) -> AnyElement {
        let value = self.value;
        let min = self.min;
        let max = self.max;
        let step = self.step;
        let unit = self.unit;
        let disabled = self.disabled;
        let a11y_label = self.label.clone();

        let mut outer = view().flex_col().gap(px(6.0)).w_full();
        if let Some(label) = self.label {
            outer = outer.child(
                text(label)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().colors.on_surface),
            );
        }

        let dec_slot = view()
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .when(!disabled, |v| {
                v.hover(|h| h.bg(move || theme().colors.surface_hover))
            })
            .child(
                icon(Lucide::Minus)
                    .size(px(13.0))
                    .text_color(move || {
                        let c = theme().colors;
                        if disabled || value.get() <= min {
                            c.on_surface_muted
                        } else {
                            c.on_surface
                        }
                    }),
            );

        let inc_slot = view()
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .when(!disabled, |v| {
                v.hover(|h| h.bg(move || theme().colors.surface_hover))
            })
            .child(
                icon(Lucide::Plus)
                    .size(px(13.0))
                    .text_color(move || {
                        let c = theme().colors;
                        if disabled || value.get() >= max {
                            c.on_surface_muted
                        } else {
                            c.on_surface
                        }
                    }),
            );

        let mut field = nsh_base::number_input()
            .value(move || Some(value.get()))
            .min(Some(min))
            .max(Some(max))
            .step(step)
            .disabled(disabled)
            .accessibility_label(a11y_label)
            .decrement_button_style(move |s| {
                s.w(px(34.0))
                    .h_full()
                    .border_r_1()
                    .border_color(move || theme().colors.border)
                    .cursor(if disabled {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    })
            })
            .decrement_button(dec_slot)
            .increment_button_style(move |s| {
                s.w(px(34.0))
                    .h_full()
                    .border_l_1()
                    .border_color(move || theme().colors.border)
                    .cursor(if disabled {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    })
            })
            .increment_button(inc_slot)
            .input_style(move |s| {
                s.flex_1()
                    .h_full()
                    .p_0()
                    .border(px(0.0))
                    .bg(AdaptiveColor::TRANSPARENT)
                    .text_center()
                    .text_size(px(13.0))
                    .font_family(move || theme().typography.font_mono)
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(move || {
                        let c = theme().colors;
                        if disabled {
                            c.on_surface_muted
                        } else {
                            c.on_surface
                        }
                    })
            })
            .on_change(move |next: &Option<f64>| {
                if let Some(v) = *next {
                    let clamped = v.clamp(min, max);
                    value.set((clamped * 1000.0).round() / 1000.0);
                }
            })
            .flex_row()
            .items_center()
            .w_full()
            .h(px(36.0))
            .overflow_hidden()
            .rounded(move || theme().radii.sm)
            .border_1()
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
                } else {
                    c.border_control
                }
            })
            .when(!disabled, |v| {
                v.focus_within(|s| {
                    s.border_color(move || theme().colors.accent_text)
                        .ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                })
            });

        if !unit.is_empty() {
            field = field.suffix(
                text(unit.trim().to_owned())
                    .pr(px(10.0))
                    .text_size(px(11.0))
                    .font_family(move || theme().typography.font_mono)
                    .text_color(move || theme().colors.on_surface_muted),
            );
        }

        outer.child(field).into_element()
    }
}