//! Multi-column responsive [`SplitView`] backed by [`nsh_base::SplitView`]
//! (sidebar / optional content / detail columns with Monograph surface ladder
//! and 1px hairline boundaries).

pub use nsh_base::{ColumnVisibility, SplitColumnWidth};
use nsh_base::split_view;
use nsh_core::prelude::*;

use crate::theme::theme;

/// Adaptive 2- or 3-column master-detail layout backed by [`nsh_base::SplitView`].
pub struct SplitView {
    sidebar: Option<AnyElement>,
    content: Option<AnyElement>,
    detail: Option<AnyElement>,
    visibility: Option<Signal<ColumnVisibility>>,
    sidebar_width: Option<SplitColumnWidth>,
    content_width: Option<SplitColumnWidth>,
    height: Option<f32>,
}

impl Default for SplitView {
    fn default() -> Self {
        Self::new()
    }
}

impl SplitView {
    pub fn new() -> Self {
        Self {
            sidebar: None,
            content: None,
            detail: None,
            visibility: None,
            sidebar_width: None,
            content_width: None,
            height: None,
        }
    }

    pub fn sidebar(mut self, sidebar: impl IntoElement) -> Self {
        self.sidebar = Some(sidebar.into_element());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_element());
        self
    }

    pub fn detail(mut self, detail: impl IntoElement) -> Self {
        self.detail = Some(detail.into_element());
        self
    }

    pub fn column_visibility(mut self, visibility: Signal<ColumnVisibility>) -> Self {
        self.visibility = Some(visibility);
        self
    }

    pub fn sidebar_width(mut self, width: SplitColumnWidth) -> Self {
        self.sidebar_width = Some(width);
        self
    }

    pub fn content_width(mut self, width: SplitColumnWidth) -> Self {
        self.content_width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
}

impl IntoElement for SplitView {
    fn into_element(self) -> AnyElement {
        let mut el = split_view()
            .w_full()
            .overflow_hidden()
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface)
            .border_1()
            .border_color(move || theme().colors.border);

        if let Some(h) = self.height {
            el = el.h(px(h));
        } else {
            el = el.h_full();
        }
        if let Some(vis) = self.visibility {
            el = el
                .column_visibility(move || Some(vis.get()))
                .on_column_visibility_change(move |next: &ColumnVisibility| vis.set(*next));
        }
        if let Some(w) = self.sidebar_width {
            el = el.sidebar_width(w);
        }
        if let Some(w) = self.content_width {
            el = el.content_width(w);
        }
        if let Some(sidebar) = self.sidebar {
            el = el.sidebar(
                view()
                    .w_full()
                    .h_full()
                    .bg(move || theme().colors.surface_sunken)
                    .child(sidebar),
            );
        }
        if let Some(content) = self.content {
            el = el.content(
                view()
                    .w_full()
                    .h_full()
                    .bg(move || theme().colors.surface_raised)
                    .child(content),
            );
        }
        if let Some(detail) = self.detail {
            el = el.detail(
                view()
                    .w_full()
                    .h_full()
                    .bg(move || theme().colors.surface)
                    .child(detail),
            );
        }

        el.into_element()
    }
}