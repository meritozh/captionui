//! Precision calibrated ruler [`Slider`] backed by [`nsh_base::Slider`] with
//! hairline track, tick marks, monochrome ink fill, WAI-ARIA keyboard steps,
//! and a clean machined circular thumb.

use std::rc::Rc;

use nsh_base::SliderValue;
use nsh_core::prelude::*;

use crate::theme::{Theme, theme};

/// Interactive horizontal slider with calibrated ruler ticks.
pub struct Slider {
    value: Signal<f64>,
    min: f64,
    max: f64,
    step: Option<f64>,
    ticks: usize,
    label: Option<SharedString>,
    unit: SharedString,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(f64)>>,
}

impl Slider {
    pub fn new(value: Signal<f64>) -> Self {
        Self {
            value,
            min: 0.0,
            max: 100.0,
            step: Some(1.0),
            ticks: 16,
            label: None,
            unit: SharedString::new_static("%"),
            disabled: false,
            on_change: None,
        }
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn step(mut self, step: Option<f64>) -> Self {
        self.step = step;
        self
    }

    pub fn ticks(mut self, count: usize) -> Self {
        self.ticks = count;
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

    pub fn on_change(mut self, handler: impl Fn(f64) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Slider {
    fn into_element(self) -> AnyElement {
        let value = self.value;
        let min = self.min;
        let max = if self.max > self.min {
            self.max
        } else {
            self.min + 1.0
        };
        let step = self.step.unwrap_or(0.0);
        let disabled = self.disabled;
        let unit = self.unit;
        let on_change = self.on_change;
        let a11y_label = self.label.clone();

        let mut outer = view().flex_col().gap(px(8.0)).w_full();

        if let Some(label) = self.label {
            let unit_for_text = unit.clone();
            outer = outer.child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        text(label)
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().colors.on_surface_secondary),
                    )
                    .child(
                        text(move || {
                            let v = value.get();
                            if (v.fract()).abs() < 1e-4 {
                                SharedString::from(format!("{v:.0}{unit_for_text}"))
                            } else {
                                SharedString::from(format!("{v:.1}{unit_for_text}"))
                            }
                        })
                        .text_size(px(12.0))
                        .font_family(move || theme().typography.font_mono)
                        .font_weight(FontWeight::MEDIUM)
                        .tabular_nums()
                        .text_color(move || theme().colors.on_surface),
                    ),
            );
        }

        // Calibrated hairline tick marks behind the headless slider rail
        let mut ticks_row = view()
            .absolute()
            .inset_0()
            .flex_row()
            .items_center()
            .justify_between()
            .pointer_events(PointerEvents::None);

        let tick_count = self.ticks.max(2);
        for i in 0..=tick_count {
            let is_major = i == 0 || i == tick_count || i % 4 == 0;
            let h = if is_major { 10.0 } else { 5.0 };
            ticks_row = ticks_row.child(
                view()
                    .w(px(1.0))
                    .h(px(h))
                    .bg(move || {
                        let c = theme().colors;
                        if is_major { c.border_control } else { c.border }
                    }),
            );
        }

        let slider_el = nsh_base::slider()
            .value(move || Some(SliderValue::Single(value.get().clamp(min, max))))
            .min(min)
            .max(max)
            .step(step)
            .disabled(disabled)
            .accessibility_label(a11y_label)
            .track_style(move |s| {
                s.relative()
                    .w_full()
                    .h(px(24.0))
                    .items_center()
                    .justify_center()
                    .cursor(if disabled {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    })
            })
            .indicator_style(|s| {
                s.relative()
                    .w_full()
                    .h(px(1.0))
                    .bg(move || theme().colors.border_control)
            })
            .range_style(move |s| {
                s.top(px(-0.5)).h(px(2.0)).bg(move || {
                    let c = theme().colors;
                    if disabled { c.on_surface_muted } else { c.ink_action }
                })
            })
            .thumb_class(if disabled {
                None
            } else {
                Some(SharedString::new_static(
                    "focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/25",
                ))
            })
            .thumb_style(move |s| {
                s.w(px(15.0))
                    .h(px(15.0))
                    .rounded(px(9999.0))
                    .bg(move || theme().colors.surface_raised)
                    .border(px(1.5))
                    .border_color(move || {
                        let c = theme().colors;
                        if disabled { c.on_surface_muted } else { c.ink_action }
                    })
                    .shadow(Theme::card_shadows())
                    .cursor(if disabled {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    })
            })
            .on_change(move |next: &SliderValue| {
                if let SliderValue::Single(v) = *next {
                    value.set(v);
                    if let Some(cb) = &on_change {
                        cb(v);
                    }
                }
            })
            .w_full();

        let stage = view()
            .relative()
            .w_full()
            .h(px(24.0))
            .px(px(7.5))
            .child(
                view()
                    .relative()
                    .w_full()
                    .h_full()
                    .child(ticks_row)
                    .child(slider_el),
            );

        if disabled {
            outer = outer.opacity(0.42);
        }
        outer.child(stage).into_element()
    }
}