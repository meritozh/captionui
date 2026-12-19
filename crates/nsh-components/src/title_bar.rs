//! Window [`TitleBar`] backed by [`nsh_base::TitleBar`] (reserves traffic-light
//! safe insets on macOS and hosts optional leading, title, and trailing slots
//! with a 1px bottom hairline).

use nsh_base::title_bar;
use nsh_core::prelude::*;

use crate::theme::theme;

/// Architectural window title bar backed by [`nsh_base::TitleBar`].
pub struct TitleBar {
    title: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    height: f32,
}

impl Default for TitleBar {
    fn default() -> Self {
        Self::new()
    }
}

impl TitleBar {
    pub fn new() -> Self {
        Self {
            title: None,
            leading: None,
            trailing: None,
            height: 44.0,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_element());
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_element());
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(32.0);
        self
    }
}

impl IntoElement for TitleBar {
    fn into_element(self) -> AnyElement {
        let mut left = view().flex_row().items_center().gap(px(8.0));
        if let Some(leading) = self.leading {
            left = left.child(leading);
        }
        if let Some(title) = self.title {
            left = left.child(
                text(title)
                    .text_size(px(12.0))
                    .font_family(move || theme().typography.font_mono)
                    .font_weight(FontWeight::MEDIUM)
                    .letter_spacing(px(0.8))
                    .text_color(move || theme().colors.on_surface_secondary),
            );
        }

        let mut row = view()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .h_full()
            .px(px(14.0))
            .child(left);

        if let Some(trailing) = self.trailing {
            row = row.child(trailing);
        }

        title_bar()
            .w_full()
            .h(px(self.height))
            .bg(move || theme().colors.surface_sunken)
            .border_b_1()
            .border_color(move || theme().colors.border)
            .child(row)
            .into_element()
    }
}