//! Interactive code [`Editor`] backed by [`nsh_base::Editor`] (multi-caret,
//! syntax highlighting, line numbers, folding, search, diagnostics, and
//! Monograph monospace framing).

use nsh_base::{EditorStyles, editor};
use nsh_core::{element::{Style, StyleRefinement}, prelude::*};

use crate::theme::{Theme, theme};

/// Full code editor surface backed by [`nsh_base::Editor`].
pub struct Editor {
    value: Signal<String>,
    language: Option<SharedString>,
    placeholder: Option<SharedString>,
    read_only: bool,
    line_numbers: bool,
    soft_wrap: bool,
    height: f32,
}

impl Editor {
    pub fn new(value: Signal<String>) -> Self {
        Self {
            value,
            language: None,
            placeholder: None,
            read_only: false,
            line_numbers: true,
            soft_wrap: false,
            height: 240.0,
        }
    }

    pub fn language(mut self, lang: impl Into<SharedString>) -> Self {
        self.language = Some(lang.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    pub fn soft_wrap(mut self, wrap: bool) -> Self {
        self.soft_wrap = wrap;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(100.0);
        self
    }
}

fn editor_styles() -> EditorStyles {
    let mut styles = EditorStyles::default();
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
    styles.active_line_number = Some(
        Style::from(StyleRefinement::default()
            .text_color(move || theme().colors.on_surface)
            ).into(),
    );
    styles.active_line = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.surface_hover.opacity(0.6))
            ).into(),
    );
    styles.selection = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.accent_halo)
            ).into(),
    );
    styles.caret = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.accent_text)
            ).into(),
    );
    styles.placeholder = Some(
        Style::from(StyleRefinement::default()
            .text_color(move || theme().colors.on_surface_muted)
            ).into(),
    );
    styles
}

impl IntoElement for Editor {
    fn into_element(self) -> AnyElement {
        let value = self.value;

        let ed = editor()
            .value(move || Some(SharedString::from(value.get())))
            .on_change(move |next: &SharedString| value.set(next.to_string()))
            .language(self.language)
            .placeholder(self.placeholder)
            .read_only(self.read_only)
            .line_numbers(self.line_numbers)
            .soft_wrap(self.soft_wrap)
            .font_family(move || Some(theme().typography.font_mono))
            .font_size(px(12.5))
            .line_height(px(20.0))
            .styles(editor_styles())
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
            .focus_within(|s| {
                s.border_color(move || theme().colors.accent_text)
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            })
            .child(ed)
            .into_element()
    }
}