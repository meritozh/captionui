//! Inline navigation [`Link`] backed by [`nsh_base::Link`] with Monograph
//! typography, subtle hover underline, and soft 3px keyboard focus halo.

use std::rc::Rc;

use nsh_base::LinkOpenWith;
use nsh_core::prelude::*;
use nsh_icon::{Icon, icon};

use crate::theme::theme;

/// Visual emphasis of a [`Link`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LinkVariant {
    /// Accent ink text (guaranteed WCAG AA against surface).
    #[default]
    Accent,
    /// Quiet monochrome primary ink with subtle hairline emphasis.
    Subtle,
}

type LinkOpenHandler = Rc<dyn Fn(&SharedString)>;

/// Accessible hyperlink backed by [`nsh_base::Link`].
pub struct Link {
    label: SharedString,
    href: Option<SharedString>,
    title: Option<SharedString>,
    open_with: LinkOpenWith,
    variant: LinkVariant,
    trailing_icon: Option<Icon>,
    current: bool,
    disabled: bool,
    on_open: Option<LinkOpenHandler>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Link {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            href: None,
            title: None,
            open_with: LinkOpenWith::System,
            variant: LinkVariant::Accent,
            trailing_icon: None,
            current: false,
            disabled: false,
            on_open: None,
            on_press: None,
        }
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn open_with(mut self, open_with: LinkOpenWith) -> Self {
        self.open_with = open_with;
        self
    }

    pub fn variant(mut self, variant: LinkVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn trailing_icon(mut self, ic: Icon) -> Self {
        self.trailing_icon = Some(ic);
        self
    }

    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_open(mut self, handler: impl Fn(&SharedString) + 'static) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }

    pub fn on_press(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Link {
    fn into_element(self) -> AnyElement {
        let variant = self.variant;
        let disabled = self.disabled;
        let label = self.label;

        let fg = move || {
            let c = theme().colors;
            if disabled {
                c.on_surface_muted
            } else {
                match variant {
                    LinkVariant::Accent => c.accent_text,
                    LinkVariant::Subtle => c.on_surface,
                }
            }
        };

        let mut el = nsh_base::link()
            .href(self.href)
            .title(self.title)
            .open_with(self.open_with)
            .current(self.current)
            .disabled(disabled)
            .accessibility_label(Some(label.clone()))
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .px(px(2.0))
            .py(px(1.0))
            .rounded(move || theme().radii.xs)
            .border_b_1()
            .border_color(AdaptiveColor::TRANSPARENT)
            .transition_colors()
            .duration(move || theme().motion.state_change_ms);

        if disabled {
            el = el.opacity(0.45);
        } else {
            el = el
                .hover(move |s| {
                    s.border_color(move || {
                        let c = theme().colors;
                        match variant {
                            LinkVariant::Accent => c.accent_text,
                            LinkVariant::Subtle => c.on_surface_muted,
                        }
                    })
                })
                .focus_visible(|s| {
                    s.ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                });
        }

        if let Some(cb) = self.on_open {
            el = el.on_open(move |href: &SharedString| cb(href));
        }
        if let Some(cb) = self.on_press {
            el = el.on_press(move |_: &()| cb());
        }

        el = el.child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg),
        );

        if let Some(ic) = self.trailing_icon {
            el = el.child(icon(ic).size(px(13.0)).text_color(fg));
        }

        el.into_element()
    }
}