//! Quiet inline [`Callout`] banner (`10px` radius, `1px` hairline border, single
//! `6px` [`StatusDot`] indicator, never a thick >1px side stripe).

use nsh_core::prelude::*;

use crate::badge::{DotTone, StatusDot};
use crate::theme::{Theme, theme};

/// Semantic tone of an inline [`Callout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalloutTone {
    #[default]
    Neutral,
    Accent,
    Success,
    Gold,
    Error,
}

impl CalloutTone {
    fn dot_tone(self) -> DotTone {
        match self {
            Self::Neutral => DotTone::Muted,
            Self::Accent => DotTone::Accent,
            Self::Success => DotTone::Success,
            Self::Gold => DotTone::Gold,
            Self::Error => DotTone::Vermilion,
        }
    }
}

/// Inline status banner following NSH Monograph's single-dot restraint.
pub struct Callout {
    tone: CalloutTone,
    title: SharedString,
    description: Option<SharedString>,
    action: Option<AnyElement>,
}

impl Callout {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            tone: CalloutTone::Neutral,
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn tone(mut self, tone: CalloutTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_element());
        self
    }
}

impl IntoElement for Callout {
    fn into_element(self) -> AnyElement {
        let is_error = self.tone == CalloutTone::Error;
        let mut copy = view().flex_col().gap(px(3.0)).flex_1().child(
            text(self.title)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().colors.on_surface),
        );

        if let Some(desc) = self.description {
            copy = copy.child(
                text(desc)
                    .text_size(px(12.0))
                    .text_color(move || theme().colors.on_surface_secondary),
            );
        }

        let mut banner = view()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(14.0))
            .w_full()
            .px(px(16.0))
            .py(px(14.0))
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || {
                let c = theme().colors;
                if is_error { c.error } else { c.border }
            })
            .shadow(Theme::card_shadows())
            .child(
                view()
                    .flex_row()
                    .items_start()
                    .gap(px(10.0))
                    .flex_1()
                    .child(view().pt(px(5.0)).child(StatusDot::new(self.tone.dot_tone()).size(6.0)))
                    .child(copy),
            );

        if let Some(action) = self.action {
            banner = banner.child(action);
        }

        banner.into_element()
    }
}