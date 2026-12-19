//! Side-by-side or unified [`DiffView`] backed by [`nsh_base::DiffView`] with
//! Monograph semantic success/vermilion diff tints and hairline gutters.

pub use nsh_base::{DiffIndicators, DiffInline, DiffLayout};
use nsh_base::{DiffViewStyles, diff_view};
use nsh_core::{element::{Style, StyleRefinement}, prelude::*};

use crate::theme::{Theme, theme};

/// Code & patch review [`DiffView`] backed by [`nsh_base::DiffView`].
pub struct DiffView {
    old_value: Option<SharedString>,
    new_value: Option<SharedString>,
    patch: Option<SharedString>,
    language: Option<SharedString>,
    layout: DiffLayout,
    inline: DiffInline,
    indicators: DiffIndicators,
    line_numbers: bool,
    height: f32,
}

impl DiffView {
    pub fn texts(old: impl Into<SharedString>, new: impl Into<SharedString>) -> Self {
        Self {
            old_value: Some(old.into()),
            new_value: Some(new.into()),
            patch: None,
            language: None,
            layout: DiffLayout::Split,
            inline: DiffInline::WordAlt,
            indicators: DiffIndicators::Bars,
            line_numbers: true,
            height: 240.0,
        }
    }

    pub fn patch(patch: impl Into<SharedString>) -> Self {
        Self {
            old_value: None,
            new_value: None,
            patch: Some(patch.into()),
            language: None,
            layout: DiffLayout::Unified,
            inline: DiffInline::WordAlt,
            indicators: DiffIndicators::Bars,
            line_numbers: true,
            height: 240.0,
        }
    }

    pub fn language(mut self, lang: impl Into<SharedString>) -> Self {
        self.language = Some(lang.into());
        self
    }

    pub fn layout(mut self, layout: DiffLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn inline(mut self, inline: DiffInline) -> Self {
        self.inline = inline;
        self
    }

    pub fn indicators(mut self, indicators: DiffIndicators) -> Self {
        self.indicators = indicators;
        self
    }

    pub fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self
    }
}

fn diff_styles() -> DiffViewStyles {
    let mut styles = DiffViewStyles::default();
    styles.gutter = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.surface_sunken)
            .border_r_1()
            .border_color(move || theme().colors.border_subtle)
            ).into(),
    );
    styles.line_number = Some(
        Style::from(StyleRefinement::default()
            .text_color(move || theme().colors.on_surface_muted)
            ).into(),
    );
    styles.line_added = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.success.opacity(0.12))
            ).into(),
    );
    styles.line_deleted = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.vermilion.opacity(0.12))
            ).into(),
    );
    styles.word_added = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.success.opacity(0.24))
            ).into(),
    );
    styles.word_deleted = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.vermilion.opacity(0.24))
            ).into(),
    );
    styles.indicator_added = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.success)
            ).into(),
    );
    styles.indicator_deleted = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.vermilion)
            ).into(),
    );
    styles.separator = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.surface_sunken)
            .text_color(move || theme().colors.on_surface_muted)
            ).into(),
    );
    styles.file_header = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.surface_sunken)
            .border_b_1()
            .border_color(move || theme().colors.border)
            .text_color(move || theme().colors.on_surface)
            ).into(),
    );
    styles
}

impl IntoElement for DiffView {
    fn into_element(self) -> AnyElement {
        let dv = diff_view()
            .old_value(self.old_value)
            .new_value(self.new_value)
            .patch(self.patch)
            .language(self.language)
            .layout(self.layout)
            .inline(self.inline)
            .indicators(self.indicators)
            .line_numbers(self.line_numbers)
            .font_family(move || Some(theme().typography.font_mono))
            .font_size(px(12.5))
            .line_height(px(20.0))
            .styles(diff_styles())
            .w_full()
            .h_full();

        view()
            .w_full()
            .h(px(self.height))
            .overflow_hidden()
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows())
            .child(dv)
            .into_element()
    }
}