//! Quiet Monograph [`Scrollbar`] backed by [`nsh_base::Scrollbar`] with thin
//! pill thumb, hover-reveal entrance, and synchronized theme tokens.

use nsh_base::{ScrollbarMode, ScrollbarMotion, ScrollbarTarget};
use nsh_core::{geometry::Axis, prelude::*};

use crate::theme::theme;

/// Overlay scrollbar attached to a scrollable [`ElementRef`].
pub struct Scrollbar {
    target: ScrollbarTarget,
    axis: Axis,
    mode: ScrollbarMode,
    min_thumb_length: f32,
}

impl Scrollbar {
    pub fn vertical(target: impl Into<ScrollbarTarget>) -> Self {
        Self {
            target: target.into(),
            axis: Axis::Vertical,
            mode: ScrollbarMode::Hover,
            min_thumb_length: 36.0,
        }
    }

    pub fn horizontal(target: impl Into<ScrollbarTarget>) -> Self {
        Self {
            target: target.into(),
            axis: Axis::Horizontal,
            mode: ScrollbarMode::Hover,
            min_thumb_length: 36.0,
        }
    }

    pub fn mode(mut self, mode: ScrollbarMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn min_thumb_length(mut self, length: f32) -> Self {
        self.min_thumb_length = length.max(16.0);
        self
    }
}

impl IntoElement for Scrollbar {
    fn into_element(self) -> AnyElement {
        let axis = self.axis;
        let mut motion = ScrollbarMotion::default();
        motion.idle = 1400.0;
        motion.enter = 110.0;
        motion.exit = 140.0;

        let bar = nsh_base::scrollbar()
            .scroll(self.target)
            .axis(axis)
            .mode(self.mode)
            .motion(motion)
            .min_thumb_length(px(self.min_thumb_length))
            .thumb_class(Some(SharedString::new_static(
                "hover:bg-muted-foreground/60 active:bg-muted-foreground/80",
            )))
            .thumb_style(move |s| {
                let base = match axis {
                    Axis::Vertical => s.w_full(),
                    Axis::Horizontal => s.h_full(),
                };
                base.rounded(px(9999.0))
                    .bg(move || theme().colors.on_surface_muted.opacity(0.32))
            });

        match axis {
            Axis::Vertical => bar
                .absolute()
                .top(px(2.0))
                .bottom(px(2.0))
                .right(px(0.0))
                .w(px(10.0))
                .p(px(2.0))
                .into_element(),
            Axis::Horizontal => bar
                .absolute()
                .left(px(2.0))
                .right(px(2.0))
                .bottom(px(0.0))
                .h(px(10.0))
                .p(px(2.0))
                .into_element(),
        }
    }
}