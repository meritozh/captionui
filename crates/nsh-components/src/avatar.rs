//! Quiet monochrome [`Avatar`] monogram circle powered by [`nsh_base::Avatar`]
//! with optional corner [`StatusDot`].

use nsh_core::prelude::*;

use crate::badge::{DotTone, StatusDot};
use crate::theme::theme;

/// Diameter scale of an [`Avatar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// Circular monogram avatar following the achromatic surface ladder.
pub struct Avatar {
    initials: SharedString,
    size: AvatarSize,
    status: Option<DotTone>,
}

impl Avatar {
    pub fn new(initials: impl Into<SharedString>) -> Self {
        Self {
            initials: initials.into(),
            size: AvatarSize::Md,
            status: None,
        }
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn status(mut self, tone: DotTone) -> Self {
        self.status = Some(tone);
        self
    }
}

impl IntoElement for Avatar {
    fn into_element(self) -> AnyElement {
        let (dim, font_size) = match self.size {
            AvatarSize::Sm => (24.0, 10.0),
            AvatarSize::Md => (32.0, 12.0),
            AvatarSize::Lg => (40.0, 14.0),
        };

        let mut circle = nsh_base::avatar()
            .name(Some(self.initials.clone()))
            .fallback_style(|s| {
                s.rounded(px(9999.0))
                    .items_center()
                    .justify_center()
                    .bg(move || theme().colors.surface_sunken)
                    .border_1()
                    .border_color(move || theme().colors.border)
            })
            .fallback(
                text(self.initials)
                    .text_size(px(font_size))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().colors.on_surface),
            )
            .relative()
            .w(px(dim))
            .h(px(dim))
            .rounded(px(9999.0));

        if let Some(tone) = self.status {
            circle = circle.child(
                view()
                    .absolute()
                    .right(px(-1.0))
                    .bottom(px(-1.0))
                    .p(px(1.5))
                    .rounded(px(9999.0))
                    .bg(move || theme().colors.surface)
                    .child(StatusDot::new(tone).size(6.0)),
            );
        }

        circle.into_element()
    }
}