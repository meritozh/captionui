//! Quiet feedback & utility atoms: [`Progress`] (backed by [`nsh_base::Progress`]),
//! [`Skeleton`], [`EmptyState`], and [`Kbd`].

use nsh_core::prelude::*;

use crate::theme::{Theme, theme};

/// Tone of a [`Progress`] fill bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressTone {
    /// Quiet monochrome carbon ink (`ink_action`).
    #[default]
    Ink,
    /// Swappable mineral accent (`accent`).
    Accent,
}

/// Hairline `3px` determinate progress bar backed by [`nsh_base::Progress`]
/// with optional tabular percentage.
pub struct Progress {
    value: Signal<f32>,
    label: Option<SharedString>,
    tone: ProgressTone,
    show_percent: bool,
}

impl Progress {
    /// `value` is normalized in `0.0..=1.0`.
    pub fn new(value: Signal<f32>) -> Self {
        Self {
            value,
            label: None,
            tone: ProgressTone::Ink,
            show_percent: true,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn tone(mut self, tone: ProgressTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn show_percent(mut self, show: bool) -> Self {
        self.show_percent = show;
        self
    }
}

impl IntoElement for Progress {
    fn into_element(self) -> AnyElement {
        let value = self.value;
        let tone = self.tone;
        let a11y_label = self.label.clone();
        let mut outer = view().flex_col().gap(px(8.0)).w_full();

        if self.label.is_some() || self.show_percent {
            let mut top = view().flex_row().items_center().justify_between();
            if let Some(label) = self.label {
                top = top.child(
                    text(label)
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().colors.on_surface_secondary),
                );
            } else {
                top = top.child(view());
            }
            if self.show_percent {
                top = top.child(
                    text(move || {
                        let pct = (value.get().clamp(0.0, 1.0) * 100.0).round();
                        SharedString::from(format!("{pct:.0}%"))
                    })
                    .text_size(px(12.0))
                    .font_family(move || theme().typography.font_mono)
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface),
                );
            }
            outer = outer.child(top);
        }

        let bar = nsh_base::progress()
            .value(move || value.get().clamp(0.0, 1.0) * 100.0)
            .accessibility_label(a11y_label)
            .track_style(|s| {
                s.w_full()
                    .h(px(3.0))
                    .rounded(px(9999.0))
                    .overflow_hidden()
                    .bg(move || theme().colors.border)
            })
            .indicator_style(move |s| {
                let base = s.h_full().rounded(px(9999.0)).bg(move || {
                    let c = theme().colors;
                    match tone {
                        ProgressTone::Ink => c.ink_action,
                        ProgressTone::Accent => c.accent,
                    }
                });
                if reduce_motion() {
                    base
                } else {
                    base.transition_all()
                        .duration(move || theme().motion.surface_enter_ms)
                        .ease_bezier(0.16, 1.0, 0.3, 1.0)
                }
            })
            .w_full();

        outer.child(bar).into_element()
    }
}

/// Low-contrast placeholder block for loading states (never confused with empty).
pub struct Skeleton {
    width: Option<f32>,
    height: f32,
    rounded_lg: bool,
}

impl Skeleton {
    pub fn line(height: f32) -> Self {
        Self {
            width: None,
            height,
            rounded_lg: false,
        }
    }

    pub fn block(width: f32, height: f32) -> Self {
        Self {
            width: Some(width),
            height,
            rounded_lg: true,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl IntoElement for Skeleton {
    fn into_element(self) -> AnyElement {
        let rounded_lg = self.rounded_lg;
        let mut el = view()
            .h(px(self.height))
            .rounded(move || {
                let r = theme().radii;
                if rounded_lg { r.lg } else { r.sm }
            })
            .bg(move || theme().colors.surface_sunken);

        el = match self.width {
            Some(w) => el.w(px(w)),
            None => el.w_full(),
        };

        if !reduce_motion() {
            el = el.animate_pulse();
        }
        el.into_element()
    }
}

/// Visual tone of an [`EmptyState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EmptyStateVariant {
    /// Quiet raised paper container (`14px` radius, `1px` hairline).
    #[default]
    Paper,
    /// Pure solid accent pigment plate with warm ivory reversed copy.
    AccentPlate,
}

/// Honest empty state shown only after a request resolves with zero items.
pub struct EmptyState {
    variant: EmptyStateVariant,
    eyebrow: Option<SharedString>,
    title: SharedString,
    description: Option<SharedString>,
    action: Option<AnyElement>,
}

impl EmptyState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            variant: EmptyStateVariant::Paper,
            eyebrow: None,
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn variant(mut self, variant: EmptyStateVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_element());
        self
    }
}

impl IntoElement for EmptyState {
    fn into_element(self) -> AnyElement {
        let is_plate = self.variant == EmptyStateVariant::AccentPlate;

        let mut box_el = view()
            .flex_col()
            .justify_between()
            .min_h(px(196.0))
            .p(px(28.0))
            .gap(px(16.0))
            .rounded(move || theme().radii.xl)
            .bg(move || {
                let c = theme().colors;
                if is_plate { c.accent } else { c.surface_raised }
            })
            .border_1()
            .border_color(move || {
                if is_plate {
                    AdaptiveColor::TRANSPARENT
                } else {
                    theme().colors.border
                }
            })
            .shadow(if is_plate {
                Theme::solid_button_shadows()
            } else {
                Theme::card_shadows()
            });

        let mut copy = view().flex_col().gap(px(6.0));
        if let Some(eyebrow) = self.eyebrow {
            let mut e = text(eyebrow)
                .text_size(px(10.0))
                .font_family(move || theme().typography.font_mono)
                .letter_spacing(px(1.1))
                .text_color(move || {
                    let c = theme().colors;
                    if is_plate {
                        c.on_accent
                    } else {
                        c.on_surface_muted
                    }
                });
            if is_plate {
                e = e.opacity(0.78);
            }
            copy = copy.child(e);
        }

        copy = copy.child(
            text(self.title)
                .text_size(px(18.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    let c = theme().colors;
                    if is_plate { c.on_accent } else { c.on_surface }
                }),
        );

        if let Some(desc) = self.description {
            let mut d = text(desc).text_size(px(13.0)).text_color(move || {
                let c = theme().colors;
                if is_plate {
                    c.on_accent
                } else {
                    c.on_surface_secondary
                }
            });
            if is_plate {
                d = d.opacity(0.88);
            }
            copy = copy.child(d);
        }

        box_el = box_el.child(copy);
        if let Some(action) = self.action {
            box_el = box_el.child(view().flex_row().child(action));
        }
        box_el.into_element()
    }
}

/// Crisp `4px`-radius monospace keyboard shortcut keycap (e.g. `⌘K`).
pub struct Kbd {
    keys: SharedString,
}

impl Kbd {
    pub fn new(keys: impl Into<SharedString>) -> Self {
        Self { keys: keys.into() }
    }
}

impl IntoElement for Kbd {
    fn into_element(self) -> AnyElement {
        view()
            .px(px(6.0))
            .py(px(2.0))
            .rounded(move || theme().radii.xs)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows())
            .child(
                text(self.keys)
                    .text_size(px(10.0))
                    .font_family(move || theme().typography.font_mono)
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .whitespace_nowrap()
                    .text_color(move || theme().colors.on_surface_secondary),
            )
            .into_element()
    }
}