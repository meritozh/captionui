//! Monochrome achromatic [`RadioGroup`] backed by headless [`nsh_base::RadioGroup`]
//! & [`nsh_base::Radio`] (full WAI-ARIA arrow-key roving focus & selection).

use nsh_core::{geometry::Axis, prelude::*};

use crate::theme::theme;

/// Layout axis of a [`RadioGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RadioAxis {
    #[default]
    Vertical,
    Horizontal,
}

/// One radio option inside [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioOption {
    pub label: SharedString,
    pub description: Option<SharedString>,
}

impl RadioOption {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            description: None,
        }
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }
}

/// Monochrome radio group bound to `Signal<usize>` with arrow-key roving focus.
pub struct RadioGroup {
    options: Vec<RadioOption>,
    selected: Signal<usize>,
    axis: RadioAxis,
    disabled: bool,
}

impl RadioGroup {
    pub fn new(options: Vec<RadioOption>, selected: Signal<usize>) -> Self {
        Self {
            options,
            selected,
            axis: RadioAxis::Vertical,
            disabled: false,
        }
    }

    pub fn axis(mut self, axis: RadioAxis) -> Self {
        self.axis = axis;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl IntoElement for RadioGroup {
    fn into_element(self) -> AnyElement {
        let selected = self.selected;
        let disabled = self.disabled;

        let core_axis = match self.axis {
            RadioAxis::Vertical => Axis::Vertical,
            RadioAxis::Horizontal => Axis::Horizontal,
        };

        let mut list = nsh_base::radio_group().axis(Some(core_axis));
        list = match self.axis {
            RadioAxis::Vertical => list.flex_col().gap(px(10.0)),
            RadioAxis::Horizontal => list.flex_row().items_center().gap(px(20.0)),
        };

        for (idx, opt) in self.options.into_iter().enumerate() {
            let circle = view()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(9999.0))
                .border_1()
                .items_center()
                .justify_center()
                .transition_colors()
                .duration(move || theme().motion.state_change_ms)
                .bg(move || {
                    let c = theme().colors;
                    if selected.get() == idx {
                        c.ink_action
                    } else if dark() {
                        c.surface_sunken
                    } else {
                        c.surface_raised
                    }
                })
                .border_color(move || {
                    let c = theme().colors;
                    if selected.get() == idx {
                        c.ink_action
                    } else {
                        c.border_control
                    }
                })
                .child(when(
                    move || selected.get() == idx,
                    || {
                        view()
                            .w(px(6.0))
                            .h(px(6.0))
                            .rounded(px(9999.0))
                            .bg(move || theme().colors.on_ink_action)
                            .into_element()
                    },
                ));

            let header_row = view()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(circle)
                .child(
                    text(opt.label.clone())
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            let c = theme().colors;
                            if disabled {
                                c.on_surface_muted
                            } else {
                                c.on_surface
                            }
                        }),
                );

            let mut item = nsh_base::radio()
                .checked(move || selected.get() == idx)
                .disabled(disabled)
                .accessibility_label(Some(opt.label))
                .on_change(move |on: &bool| {
                    if *on {
                        selected.set(idx);
                    }
                })
                .flex_col()
                .gap(px(3.0))
                .cursor(if disabled {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                })
                .child(header_row);

            if let Some(desc) = opt.description {
                item = item.child(
                    view().pl(px(26.0)).child(
                        text(desc)
                            .text_size(px(12.0))
                            .text_color(move || theme().colors.on_surface_secondary),
                    ),
                );
            }

            if disabled {
                item = item.opacity(0.42);
            } else {
                item = item.focus_visible(|s| {
                    s.rounded(px(6.0))
                        .ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                });
            }

            list = list.child(item);
        }

        list.into_element()
    }
}