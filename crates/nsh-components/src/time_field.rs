//! Segmented tabular [`TimeField`] backed by [`nsh_base::TimeField`]
//! (`36px / 6px` Monograph input chrome, keyboard segment stepping, tabular
//! monospace numerals, and soft focus halo).

pub use nsh_base::{HourCycle, TimeOfDay, TimePrecision};
use nsh_base::time_field;
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::theme;

/// Segmented time input backed by [`nsh_base::TimeField`].
pub struct TimeField {
    value: Signal<TimeOfDay>,
    precision: TimePrecision,
    hour_cycle: HourCycle,
    min: Option<TimeOfDay>,
    max: Option<TimeOfDay>,
    label: Option<SharedString>,
    disabled: bool,
}

impl TimeField {
    pub fn new(value: Signal<TimeOfDay>) -> Self {
        Self {
            value,
            precision: TimePrecision::Minute,
            hour_cycle: HourCycle::H23,
            min: None,
            max: None,
            label: None,
            disabled: false,
        }
    }

    pub fn precision(mut self, precision: TimePrecision) -> Self {
        self.precision = precision;
        self
    }

    pub fn hour_cycle(mut self, hour_cycle: HourCycle) -> Self {
        self.hour_cycle = hour_cycle;
        self
    }

    pub fn min(mut self, min: TimeOfDay) -> Self {
        self.min = Some(min);
        self
    }

    pub fn max(mut self, max: TimeOfDay) -> Self {
        self.max = Some(max);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl IntoElement for TimeField {
    fn into_element(self) -> AnyElement {
        let value = self.value;
        let disabled = self.disabled;
        let a11y = self.label.clone();

        let mut outer = view().flex_col().gap(px(6.0));
        if let Some(label) = self.label {
            outer = outer.child(
                text(label)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().colors.on_surface),
            );
        }

        let mut field = time_field()
            .value(move || Some(value.get()))
            .precision(self.precision)
            .hour_cycle(self.hour_cycle)
            .disabled(disabled)
            .accessibility_label(a11y)
            .on_change(move |next: &TimeOfDay| value.set(*next))
            .segment_class(Some(SharedString::new_static(
                "focus:bg-foreground focus:text-background",
            )))
            .segment_style(|s| {
                s.px(px(4.0))
                    .py(px(2.0))
                    .rounded(move || theme().radii.xs)
                    .text_size(px(13.0))
                    .font_family(move || theme().typography.font_mono)
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface)
            })
            .separator_style(|s| {
                s.px(px(1.0))
                    .text_size(px(13.0))
                    .font_family(move || theme().typography.font_mono)
                    .text_color(move || theme().colors.on_surface_muted)
            })
            .items_center()
            .gap(px(2.0));

        if let Some(min) = self.min {
            field = field.min(Some(min));
        }
        if let Some(max) = self.max {
            field = field.max(Some(max));
        }

        let shell = view()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .h(px(36.0))
            .px(px(12.0))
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
            .when(disabled, |v| v.opacity(0.45))
            .when(!disabled, |v| {
                v.focus_within(|s| {
                    s.border_color(move || theme().colors.accent_text)
                        .ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                })
            })
            .child(
                icon(Lucide::Clock)
                    .size(px(14.0))
                    .text_color(move || theme().colors.on_surface_muted),
            )
            .child(field);

        outer.child(shell).into_element()
    }
}