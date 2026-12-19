//! Segmented verification code [`OtpInput`] (`6px` radius discrete tabular
//! monospace cells backed by [`nsh_base::OtpInput`] for native hidden-input
//! capture, IME normalization, paste, selection pinning, and blinking caret).

use nsh_base::{OtpInputValidationType, otp_input};
use nsh_core::prelude::*;

use crate::theme::theme;

/// Discrete N-digit code input (`4` to `8` cells) bound to `Signal<String>`.
pub struct OtpInput {
    code: Signal<String>,
    length: usize,
    label: Option<SharedString>,
}

impl OtpInput {
    pub fn new(code: Signal<String>, length: usize) -> Self {
        Self {
            code,
            length: length.clamp(4, 8),
            label: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl IntoElement for OtpInput {
    fn into_element(self) -> AnyElement {
        let code = self.code;
        let len = self.length;
        let a11y_label = self.label.clone();

        let mut outer = view().flex_col().gap(px(8.0));
        if let Some(label) = self.label {
            outer = outer.child(
                text(label)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().colors.on_surface),
            );
        }

        let field = otp_input()
            .length(len as u32)
            .validation_type(OtpInputValidationType::Alphanumeric)
            .value(move || Some(SharedString::from(code.get())))
            .on_change(move |next: &SharedString| {
                code.set(next.to_string());
            })
            .accessibility_label(a11y_label)
            .group_style(|s| s.flex_row().items_center().gap(px(8.0)))
            .cell_class(Some(SharedString::new_static(
                "focus:border-[1.5px] focus:border-ring focus:ring-[3px] focus:ring-ring/25",
            )))
            .cell_style(|s| {
                s.w(px(40.0))
                    .h(px(44.0))
                    .rounded(move || theme().radii.sm)
                    .border_1()
                    .border_color(move || theme().colors.border_control)
                    .ring(px(0.0))
                    .ring_color(move || theme().colors.accent_halo)
                    .items_center()
                    .justify_center()
                    .text_center()
                    .text_size(px(16.0))
                    .font_family(move || theme().typography.font_mono)
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface)
                    .transition_colors()
                    .duration(move || theme().motion.state_change_ms)
                    .bg(move || {
                        let c = theme().colors;
                        if dark() {
                            c.surface_sunken
                        } else {
                            c.surface_raised
                        }
                    })
            })
            .caret_style(|s| {
                s.w(px(1.5))
                    .h(px(18.0))
                    .rounded(px(1.0))
                    .bg(move || theme().colors.accent_text)
            });

        outer.child(field).into_element()
    }
}