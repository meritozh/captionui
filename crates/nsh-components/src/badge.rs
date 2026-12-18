//! Quiet single-point [`StatusDot`] markers and compact monospace [`Badge`]s.

use nsh_core::prelude::*;

use crate::theme::theme;

/// Pigment tone of a 5px [`StatusDot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DotTone {
    #[default]
    Accent,
    Vermilion,
    Gold,
    Success,
    Muted,
}

/// A 5px single-point pigment marker replacing loud colored status pills.
pub struct StatusDot {
    tone: DotTone,
    size: f32,
}

impl StatusDot {
    pub fn new(tone: DotTone) -> Self {
        Self { tone, size: 5.0 }
    }

    pub fn size(mut self, diameter: f32) -> Self {
        self.size = diameter;
        self
    }
}

impl IntoElement for StatusDot {
    fn into_element(self) -> AnyElement {
        let tone = self.tone;
        view()
            .w(px(self.size))
            .h(px(self.size))
            .rounded(px(9999.0))
            .bg(move || {
                let c = theme().colors;
                match tone {
                    DotTone::Accent => c.accent_text,
                    DotTone::Vermilion => c.vermilion,
                    DotTone::Gold => c.gold_fill,
                    DotTone::Success => c.success,
                    DotTone::Muted => c.on_surface_muted,
                }
            })
            .into_element()
    }
}

/// Visual role of a compact [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    #[default]
    Neutral,
    Accent,
    Vermilion,
    Gold,
    Success,
    Warning,
}

/// Compact `4px`-radius monospace badge (`label-meta`).
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
    dot: Option<DotTone>,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::Neutral,
            dot: None,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn dot(mut self, tone: DotTone) -> Self {
        self.dot = Some(tone);
        self
    }
}

impl IntoElement for Badge {
    fn into_element(self) -> AnyElement {
        let variant = self.variant;
        let mut pill = view()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            .h(px(22.0))
            .px(px(7.0))
            .rounded(move || theme().radii.xs)
            .border_1()
            .bg(move || {
                let c = theme().colors;
                match variant {
                    BadgeVariant::Neutral => c.surface_sunken,
                    BadgeVariant::Accent => c.accent,
                    BadgeVariant::Vermilion => c.vermilion,
                    BadgeVariant::Gold => c.gold_fill,
                    BadgeVariant::Success => c.success,
                    BadgeVariant::Warning => c.warning,
                }
            })
            .border_color(move || {
                let c = theme().colors;
                match variant {
                    BadgeVariant::Neutral => c.border,
                    BadgeVariant::Accent
                    | BadgeVariant::Vermilion
                    | BadgeVariant::Gold
                    | BadgeVariant::Success
                    | BadgeVariant::Warning => AdaptiveColor::TRANSPARENT,
                }
            });

        if let Some(tone) = self.dot {
            pill = pill.child(StatusDot::new(tone));
        }

        pill.child(
            text(self.label)
                .text_size(px(10.0))
                .font_family(move || theme().typography.font_mono)
                .font_weight(FontWeight::MEDIUM)
                .letter_spacing(px(0.8))
                .tabular_nums()
                .whitespace_nowrap()
                .text_color(move || {
                    let c = theme().colors;
                    match variant {
                        BadgeVariant::Neutral => c.on_surface,
                        BadgeVariant::Accent => c.on_accent,
                        BadgeVariant::Vermilion => c.on_vermilion,
                        BadgeVariant::Gold => c.on_gold_fill,
                        BadgeVariant::Success => c.on_success,
                        BadgeVariant::Warning => c.on_warning,
                    }
                }),
        )
        .into_element()
    }
}