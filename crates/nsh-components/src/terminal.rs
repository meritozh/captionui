//! Native virtualized [`Terminal`] emulator surface backed by
//! [`nsh_base::Terminal`] with Monograph sunken surface palette, crisp
//! monospace typography, and hairline frame.

use std::rc::Rc;

pub use nsh_base::{TerminalAnsi, TerminalApi, TerminalPalette};
use nsh_base::terminal;
use nsh_core::prelude::*;

use crate::theme::{Theme, theme};

type TerminalDataHandler = Rc<dyn Fn(&SharedString)>;

/// Terminal emulator view backed by [`nsh_base::Terminal`].
pub struct Terminal {
    scrollback: u32,
    read_only: bool,
    height: f32,
    accessibility_label: Option<SharedString>,
    on_data: Option<TerminalDataHandler>,
}

impl Default for Terminal {
    fn default() -> Self {
        Self::new()
    }
}

impl Terminal {
    pub fn new() -> Self {
        Self {
            scrollback: 1000,
            read_only: false,
            height: 220.0,
            accessibility_label: None,
            on_data: None,
        }
    }

    pub fn scrollback(mut self, lines: u32) -> Self {
        self.scrollback = lines;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(100.0);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn on_data(mut self, handler: impl Fn(&SharedString) + 'static) -> Self {
        self.on_data = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Terminal {
    fn into_element(self) -> AnyElement {
        let mut el = terminal()
            .scrollback(self.scrollback)
            .read_only(self.read_only)
            .accessibility_label(self.accessibility_label)
            .font_family(move || Some(theme().typography.font_mono))
            .font_size(px(12.5))
            .line_height(px(18.0))
            .palette(move || {
                let c = theme().colors;
                let is_dark = dark();
                let mut pal = TerminalPalette::default();
                pal.foreground = Some(if is_dark { c.on_surface.dark } else { c.on_surface.light });
                pal.background = Some(if is_dark {
                    c.surface_sunken.dark
                } else {
                    c.surface_sunken.light
                });
                Some(pal)
            })
            .w_full()
            .h_full();

        if let Some(cb) = self.on_data {
            el = el.on_data(move |data: &SharedString| cb(data));
        }

        view()
            .w_full()
            .h(px(self.height))
            .p(px(10.0))
            .overflow_hidden()
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_sunken)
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