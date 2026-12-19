//! Editorial Markdown & HTML [`TextView`] backed by [`nsh_base::TextView`]
//! with NSH Monograph typography, calm CJK/Latin rhythm, hairline tables,
//! and accent link roles.

use std::rc::Rc;

pub use nsh_base::{MarkdownOptions, TextViewLinkPressEvent, TextViewLinks};
use nsh_base::{TextViewPart, TextViewParts, text_view};
use nsh_core::prelude::*;

use crate::theme::theme;

type LinkPressHandler = Rc<dyn Fn(&TextViewLinkPressEvent)>;

/// Styled Markdown / HTML document viewer backed by [`nsh_base::TextView`].
pub struct TextView {
    markdown: Option<SharedString>,
    html: Option<SharedString>,
    selectable: bool,
    links: TextViewLinks,
    options: MarkdownOptions,
    on_link_press: Option<LinkPressHandler>,
}

impl TextView {
    pub fn markdown(src: impl Into<SharedString>) -> Self {
        Self {
            markdown: Some(src.into()),
            html: None,
            selectable: true,
            links: TextViewLinks::Report,
            options: MarkdownOptions::default(),
            on_link_press: None,
        }
    }

    pub fn html(src: impl Into<SharedString>) -> Self {
        Self {
            markdown: None,
            html: Some(src.into()),
            selectable: true,
            links: TextViewLinks::Report,
            options: MarkdownOptions::default(),
            on_link_press: None,
        }
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn links(mut self, links: TextViewLinks) -> Self {
        self.links = links;
        self
    }

    pub fn options(mut self, options: MarkdownOptions) -> Self {
        self.options = options;
        self
    }

    pub fn on_link_press(mut self, handler: impl Fn(&TextViewLinkPressEvent) + 'static) -> Self {
        self.on_link_press = Some(Rc::new(handler));
        self
    }
}

fn monograph_parts() -> TextViewParts {
    TextViewParts::new()
        .part(TextViewPart::Root, |s| {
            s.text_size(px(14.0))
                .line_height(px(23.0))
                .text_color(move || theme().colors.on_surface)
        })
        .part(TextViewPart::Heading1, |s| {
            s.text_size(px(22.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().colors.on_surface)
        })
        .part(TextViewPart::Heading2, |s| {
            s.text_size(px(17.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().colors.on_surface)
        })
        .part(TextViewPart::Heading3, |s| {
            s.text_size(px(15.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().colors.on_surface)
        })
        .part(TextViewPart::Blockquote, |s| {
            s.border_l(px(2.0))
                .border_color(move || theme().colors.border_control)
                .pl(px(12.0))
                .text_color(move || theme().colors.on_surface_secondary)
        })
        .part(TextViewPart::Link, |s| {
            s.text_color(move || theme().colors.accent_text)
        })
        .part(TextViewPart::Code, |s| {
            s.px(px(5.0))
                .py(px(1.5))
                .rounded(move || theme().radii.xs)
                .bg(move || theme().colors.surface_sunken)
                .font_family(move || theme().typography.font_mono)
                .text_size(px(12.0))
        })
        .part(TextViewPart::CodeBlock, |s| {
            s.p(px(14.0))
                .rounded(move || theme().radii.lg)
                .bg(move || theme().colors.surface_sunken)
                .border_1()
                .border_color(move || theme().colors.border)
                .font_family(move || theme().typography.font_mono)
                .text_size(px(12.0))
        })
        .part(TextViewPart::Rule, |s| {
            s.h(px(1.0)).bg(move || theme().colors.border)
        })
}

impl IntoElement for TextView {
    fn into_element(self) -> AnyElement {
        provide_context(monograph_parts());
        let mut el = text_view()
            .markdown(self.markdown)
            .html(self.html)
            .selectable(self.selectable)
            .links(self.links)
            .options(self.options)
            .w_full();

        if let Some(cb) = self.on_link_press {
            el = el.on_link_press(move |ev: &TextViewLinkPressEvent| cb(ev));
        }

        el.into_element()
    }
}