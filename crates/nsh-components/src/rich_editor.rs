//! Structured prose [`RichEditor`] backed by [`nsh_base::rich_editor::view::RichEditor`]
//! (ProseMirror / Tiptap document kernel with Monograph typography, calm prose
//! spacing, hairline frame, and soft focus halo).

use nsh_base::rich_editor::view::{EditorSession, RichEditorStyles, rich_editor};
use nsh_core::{element::{Style, StyleRefinement}, prelude::*};
use serde_json::Value;

use crate::theme::{Theme, theme};

/// Prose document editor backed by [`nsh_base::rich_editor::view::RichEditor`].
pub struct RichEditor {
    session: Option<EditorSession>,
    content: Option<Value>,
    placeholder: SharedString,
    editable: bool,
    height: f32,
}

impl Default for RichEditor {
    fn default() -> Self {
        Self::new()
    }
}

impl RichEditor {
    pub fn new() -> Self {
        Self {
            session: None,
            content: None,
            placeholder: SharedString::new_static("开始编写内容..."),
            editable: true,
            height: 220.0,
        }
    }

    pub fn session(mut self, session: EditorSession) -> Self {
        self.session = Some(session);
        self
    }

    pub fn content(mut self, content: Value) -> Self {
        self.content = Some(content);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(100.0);
        self
    }
}

fn rich_editor_styles() -> RichEditorStyles {
    let mut styles = RichEditorStyles::default();
    styles.content = Some(
        Style::from(StyleRefinement::default()
            .p(px(16.0))
            .text_size(px(14.0))
            .line_height(px(23.0))
            .text_color(move || theme().colors.on_surface)
            ).into(),
    );
    styles.caret = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.accent_text)
            ).into(),
    );
    styles.selection = Some(
        Style::from(StyleRefinement::default()
            .bg(move || theme().colors.accent_halo)
            ).into(),
    );
    styles.placeholder = Some(
        Style::from(StyleRefinement::default()
            .text_color(move || theme().colors.on_surface_muted)
            ).into(),
    );
    styles
}

impl IntoElement for RichEditor {
    fn into_element(self) -> AnyElement {
        let mut el = rich_editor()
            .editable(self.editable)
            .placeholder(Some(self.placeholder))
            .styles(rich_editor_styles())
            .w_full()
            .h_full();

        if let Some(session) = self.session {
            el = el.editor(Some(session));
        }
        if let Some(content) = self.content {
            el = el.content(Some(content));
        }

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
            .child(el)
            .into_element()
    }
}