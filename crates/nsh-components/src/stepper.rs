//! Quiet monochrome multi-step [`Stepper`] with hairline connectors, tabular
//! step indices, and [`nsh_base::Button`] keyboard activation.

use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::theme;

/// One step definition inside a [`Stepper`].
#[derive(Debug, Clone)]
pub struct StepItem {
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
}

impl StepItem {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

/// Horizontal step indicator bound to `active: Signal<usize>` (0-based).
pub struct Stepper {
    steps: Vec<StepItem>,
    active: Signal<usize>,
    interactive: bool,
}

impl Stepper {
    pub fn new(steps: Vec<StepItem>, active: Signal<usize>) -> Self {
        Self {
            steps,
            active,
            interactive: true,
        }
    }

    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }
}

impl IntoElement for Stepper {
    fn into_element(self) -> AnyElement {
        let active = self.active;
        let interactive = self.interactive;
        let len = self.steps.len();

        let mut bar = view().flex_row().items_center().w_full().gap(px(12.0));

        for (idx, step) in self.steps.into_iter().enumerate() {
            let step_label = step.title.clone();
            let badge = view()
                .w(px(22.0))
                .h(px(22.0))
                .rounded(px(9999.0))
                .border_1()
                .items_center()
                .justify_center()
                .transition_colors()
                .duration(move || theme().motion.state_change_ms)
                .bg(move || {
                    let c = theme().colors;
                    if active.get() >= idx {
                        c.ink_action
                    } else {
                        c.surface_raised
                    }
                })
                .border_color(move || {
                    let c = theme().colors;
                    if active.get() >= idx {
                        c.ink_action
                    } else {
                        c.border_control
                    }
                })
                .child(dynamic(move || {
                    if active.get() > idx {
                        icon(Lucide::Check)
                            .size(px(11.0))
                            .text_color(move || theme().colors.on_ink_action)
                            .into_element()
                    } else {
                        text(SharedString::from((idx + 1).to_string()))
                            .text_size(px(11.0))
                            .font_family(move || theme().typography.font_mono)
                            .font_weight(FontWeight::MEDIUM)
                            .tabular_nums()
                            .text_color(move || {
                                let c = theme().colors;
                                if active.get() >= idx {
                                    c.on_ink_action
                                } else {
                                    c.on_surface_muted
                                }
                            })
                            .into_element()
                    }
                }));

            let mut copy = view().flex_col().gap(px(1.0)).child(
                text(step.title)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .text_color(move || {
                        let c = theme().colors;
                        if active.get() >= idx {
                            c.on_surface
                        } else {
                            c.on_surface_muted
                        }
                    }),
            );
            if let Some(sub) = step.subtitle {
                copy = copy.child(
                    text(sub)
                        .text_size(px(11.0))
                        .whitespace_nowrap()
                        .text_color(move || theme().colors.on_surface_muted),
                );
            }

            let node = if interactive {
                nsh_base::button()
                    .accessibility_label(Some(step_label))
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(move || theme().radii.xs)
                    .cursor(Cursor::Pointer)
                    .focus_visible(|s| {
                        s.ring(px(2.0))
                            .ring_color(move || theme().colors.accent_halo)
                    })
                    .on_press(move || active.set(idx))
                    .child(badge)
                    .child(copy)
                    .into_element()
            } else {
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(badge)
                    .child(copy)
                    .into_element()
            };

            bar = bar.child(node);

            if idx + 1 < len {
                let fill = animated_value(if active.get_untracked() > idx { 1.0 } else { 0.0 });
                effect(move || {
                    let target = if active.get() > idx { 1.0 } else { 0.0 };
                    if reduce_motion() {
                        fill.set(target);
                    } else {
                        let ms = theme().motion.surface_enter_ms;
                        drop(fill.timing(target, ms, Easing::Bezier(0.16, 1.0, 0.3, 1.0)));
                    }
                });

                bar = bar.child(
                    view()
                        .relative()
                        .flex_1()
                        .h(px(1.0))
                        .bg(move || theme().colors.border)
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .origin_left()
                                .bg(move || theme().colors.ink_action)
                                .bind_transform(nsh_core::TransformKind::ScaleX, &fill),
                        ),
                );
            }
        }

        bar.into_element()
    }
}