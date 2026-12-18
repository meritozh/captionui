//! Precision [`SearchInput`] (`36px` height, `6px` radius, soft 3px focus halo,
//! automatic clear affordance when non-empty, optional [`Kbd`] shortcut hint).

use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::feedback::Kbd;
use crate::theme::theme;

/// Single-line search input with automatic clear button and shortcut hint.
pub struct SearchInput {
    query: Signal<String>,
    placeholder: SharedString,
    shortcut: Option<SharedString>,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(String)>>,
}

impl SearchInput {
    pub fn new(query: Signal<String>) -> Self {
        Self {
            query,
            placeholder: SharedString::new_static("搜索..."),
            shortcut: None,
            disabled: false,
            on_change: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        self.shortcut = Some(key.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(String) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for SearchInput {
    fn into_element(self) -> AnyElement {
        let query = self.query;
        let disabled = self.disabled;
        let shortcut = self.shortcut;
        let on_change = self.on_change;
        let on_clear = on_change.clone();

        let mut field = view()
            .flex_row()
            .items_center()
            .w_full()
            .h(px(36.0))
            .px(px(12.0))
            .gap(px(8.0))
            .rounded(move || theme().radii.sm)
            .border_1()
            .transition_colors()
            .duration(move || theme().motion.state_change_ms)
            .bg(move || {
                let c = theme().colors;
                if disabled || dark() {
                    c.surface_sunken
                } else {
                    c.surface_raised
                }
            })
            .border_color(move || {
                let c = theme().colors;
                if disabled {
                    c.border_subtle
                } else {
                    c.border_control
                }
            })
            .child(
                icon(Lucide::Search)
                    .size(px(14.0))
                    .text_color(move || theme().colors.on_surface_muted),
            );

        if !disabled {
            field = field.focus_within(|s| {
                s.border_color(move || theme().colors.accent_text)
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            });
        }

        let native = nsh_base::input()
            .flex_1()
            .h_full()
            .value(move || query.get())
            .placeholder(self.placeholder.to_string())
            .readonly(disabled)
            .text_size(px(13.0))
            .text_color(move || {
                let c = theme().colors;
                if disabled {
                    c.on_surface_muted
                } else {
                    c.on_surface
                }
            })
            .placeholder_color(move || {
                let c = theme().colors.on_surface_muted;
                if dark() { c.dark } else { c.light }
            })
            .caret_color(move || {
                let c = theme().colors.accent_text;
                if dark() { c.dark } else { c.light }
            })
            .on_change(move |next: &str| {
                if !disabled {
                    query.set(next.to_owned());
                    if let Some(cb) = &on_change {
                        cb(next.to_owned());
                    }
                }
            });

        let trailing = dynamic(move || {
            let empty = query.get().is_empty();
            if !empty && !disabled {
                let on_clear = on_clear.clone();
                nsh_base::button()
                    .accessibility_label(Some(SharedString::new_static("Clear search")))
                    .w(px(20.0))
                    .h(px(20.0))
                    .rounded(px(4.0))
                    .items_center()
                    .justify_center()
                    .cursor(Cursor::Pointer)
                    .hover(|s| s.bg(move || theme().colors.surface_hover))
                    .focus_visible(|s| {
                        s.ring(px(2.0))
                            .ring_color(move || theme().colors.accent_halo)
                    })
                    .on_press(move || {
                        query.set(String::new());
                        if let Some(cb) = &on_clear {
                            cb(String::new());
                        }
                    })
                    .child(
                        icon(Lucide::X)
                            .size(px(12.0))
                            .text_color(move || theme().colors.on_surface_muted),
                    )
                    .into_element()
            } else if let Some(ref sc) = shortcut {
                Kbd::new(sc.clone()).into_element()
            } else {
                view().into_element()
            }
        });

        field.child(native).child(trailing).into_element()
    }
}