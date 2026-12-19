//! Quiet monochrome [`Avatar`] monogram circle and stacked [`AvatarGroup`]
//! powered by [`nsh_base::Avatar`] and [`nsh_base::AvatarGroup`].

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

/// Overlapping stack of [`Avatar`]s with automatic overflow counter backed by
/// [`nsh_base::AvatarGroup`].
pub struct AvatarGroup {
    avatars: Vec<Avatar>,
    limit: u32,
    size: AvatarSize,
    accessibility_label: Option<SharedString>,
}

impl AvatarGroup {
    pub fn new(avatars: Vec<Avatar>) -> Self {
        Self {
            avatars,
            limit: 3,
            size: AvatarSize::Md,
            accessibility_label: None,
        }
    }

    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = limit.max(1);
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl IntoElement for AvatarGroup {
    fn into_element(self) -> AnyElement {
        let total = self.avatars.len();
        let limit = self.limit as usize;
        let overflow_count = total.saturating_sub(limit);
        let (dim, font_size) = match self.size {
            AvatarSize::Sm => (24.0, 10.0),
            AvatarSize::Md => (32.0, 11.0),
            AvatarSize::Lg => (40.0, 12.0),
        };

        let mut group = nsh_base::avatar_group()
            .limit(self.limit)
            .accessibility_label(self.accessibility_label)
            .overflow_style(move |s| {
                s.w(px(dim))
                    .h(px(dim))
                    .ml(px(-8.0))
                    .rounded(px(9999.0))
                    .items_center()
                    .justify_center()
                    .bg(move || theme().colors.surface_sunken)
                    .border(px(2.0))
                    .border_color(move || theme().colors.surface)
            })
            .overflow(
                text(SharedString::from(format!("+{overflow_count}")))
                    .text_size(px(font_size))
                    .font_family(move || theme().typography.font_mono)
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface_secondary),
            )
            .flex_row()
            .items_center();

        for (idx, av) in self.avatars.into_iter().enumerate() {
            let mut slot = view()
                .rounded(px(9999.0))
                .border(px(2.0))
                .border_color(move || theme().colors.surface)
                .child(av.size(self.size));
            if idx > 0 {
                slot = slot.ml(px(-8.0));
            }
            group = group.child(slot);
        }

        group.into_element()
    }
}