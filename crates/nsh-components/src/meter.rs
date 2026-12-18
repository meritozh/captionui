//! Precision circular [`RadialGauge`] (rendered via native `nsh-core` Canvas 2D)
//! and quiet 5-step [`Rating`] backed by [`nsh_base::Button`] triggers.

use std::f32::consts::{FRAC_PI_2, TAU};

use nsh_core::prelude::*;

use crate::theme::theme;

/// Native Canvas 2D circular precision gauge with calibrated hairline track.
pub struct RadialGauge {
    value: Signal<f32>,
    size: f32,
    label: Option<SharedString>,
    use_accent: bool,
}

impl RadialGauge {
    /// `value` is normalized in `0.0..=1.0`.
    pub fn new(value: Signal<f32>) -> Self {
        Self {
            value,
            size: 92.0,
            label: None,
            use_accent: false,
        }
    }

    pub fn size(mut self, diameter: f32) -> Self {
        self.size = diameter;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn accent(mut self) -> Self {
        self.use_accent = true;
        self
    }
}

impl IntoElement for RadialGauge {
    fn into_element(self) -> AnyElement {
        let value = self.value;
        let size = self.size;
        let use_accent = self.use_accent;

        let anim = animated_value(value.get_untracked().clamp(0.0, 1.0));
        effect(move || {
            let target = value.get().clamp(0.0, 1.0);
            if reduce_motion() {
                anim.set(target);
            } else {
                let ms = theme().motion.surface_enter_ms + 40.0;
                drop(anim.timing(target, ms, Easing::Bezier(0.16, 1.0, 0.3, 1.0)));
            }
        });
        let end_angle = anim.mul(TAU).add(-FRAC_PI_2);

        let ring = nsh_core::element::canvas(move || {
            let t = theme();
            let is_dark = dark();
            let cx = size * 0.5;
            let cy = size * 0.5;
            let r = (size * 0.5) - 6.0;

            let track_color = if is_dark {
                t.colors.border.dark
            } else {
                t.colors.border.light
            };
            let arc_color = if use_accent {
                if is_dark {
                    t.colors.accent_text.dark
                } else {
                    t.colors.accent.light
                }
            } else if is_dark {
                t.colors.ink_action.dark
            } else {
                t.colors.ink_action.light
            };

            Painter::new()
                .line_width(1.5)
                .stroke_color(track_color)
                .begin_path()
                .arc(cx, cy, r, 0.0, TAU)
                .stroke()
                .line_width(2.0)
                .stroke_color(arc_color)
                .begin_path()
                .arc(cx, cy, r, -FRAC_PI_2, &end_angle)
                .stroke()
        })
        .w(px(size))
        .h(px(size));

        let center_readout = view()
            .absolute()
            .inset_0()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                text(move || {
                    SharedString::from(format!("{:.0}%", value.get().clamp(0.0, 1.0) * 100.0))
                })
                .text_size(px(15.0))
                .font_family(move || theme().typography.font_mono)
                .font_weight(FontWeight::MEDIUM)
                .tabular_nums()
                .text_color(move || theme().colors.on_surface),
            );

        let mut col = view()
            .role(AccessibilityRole::Summary)
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .child(
                view()
                    .relative()
                    .w(px(size))
                    .h(px(size))
                    .child(ring)
                    .child(center_readout),
            );

        if let Some(label) = self.label {
            col = col.child(
                text(label)
                    .text_size(px(11.0))
                    .font_family(move || theme().typography.font_mono)
                    .letter_spacing(px(0.8))
                    .text_color(move || theme().colors.on_surface_muted),
            );
        }

        col.into_element()
    }
}

/// Interactive 5-step matte-gold rating control backed by [`nsh_base::Button`].
pub struct Rating {
    value: Signal<u8>,
    max: u8,
}

impl Rating {
    pub fn new(value: Signal<u8>) -> Self {
        Self { value, max: 5 }
    }

    pub fn max(mut self, max: u8) -> Self {
        self.max = max.clamp(1, 10);
        self
    }
}

impl IntoElement for Rating {
    fn into_element(self) -> AnyElement {
        let value = self.value;
        let max = self.max;
        let mut row = view().flex_row().items_center().gap(px(4.0));
        for star in 1..=max {
            let pop = animated_value(1.0);
            let a11y = SharedString::from(format!("Rate {star} of {max}"));
            row = row.child(
                nsh_base::button()
                    .accessibility_label(Some(a11y))
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(move || theme().radii.xs)
                    .items_center()
                    .justify_center()
                    .cursor(Cursor::Pointer)
                    .hover(|s| s.bg(move || theme().colors.surface_hover))
                    .focus_visible(|s| {
                        s.ring(px(2.0))
                            .ring_color(move || theme().colors.accent_halo)
                    })
                    .bind_scale(&pop)
                    .on_press(move || {
                        value.set(star);
                        if !reduce_motion() {
                            spawn(async move {
                                let _ = pop.timing(1.24, 90.0, Easing::EaseOut).await;
                                let _ = pop
                                    .timing(1.0, 140.0, Easing::Bezier(0.16, 1.0, 0.3, 1.0))
                                    .await;
                            });
                        }
                    })
                    .child(
                        text(move || {
                            if value.get() >= star {
                                SharedString::new_static("★")
                            } else {
                                SharedString::new_static("☆")
                            }
                        })
                        .text_size(px(15.0))
                        .text_color(move || {
                            let c = theme().colors;
                            if value.get() >= star {
                                c.gold_fill
                            } else {
                                c.border_control
                            }
                        }),
                    ),
            );
        }
        row.into_element()
    }
}