//! Clean settings [`ListView`] / [`ListRow`] (with [`nsh_base::Button`] for
//! interactive rows) and two-column key-value [`PropertyList`] for inspector
//! drawers and detail panels.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::theme::{Theme, theme};

/// One item inside a [`ListView`].
pub struct ListRow {
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl ListRow {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            leading: None,
            trailing: None,
            on_press: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading = Some(el.into_element());
        self
    }

    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_element());
        self
    }

    pub fn on_press(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

/// Hairline-divided settings/action list (cardless by default, or contained).
pub struct ListView {
    rows: Vec<ListRow>,
    contained: bool,
}

impl Default for ListView {
    fn default() -> Self {
        Self::new()
    }
}

impl ListView {
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            contained: false,
        }
    }

    /// Wrap rows inside a `10px` raised containment surface.
    pub fn contained(mut self) -> Self {
        self.contained = true;
        self
    }

    pub fn row(mut self, row: ListRow) -> Self {
        self.rows.push(row);
        self
    }
}

impl IntoElement for ListView {
    fn into_element(self) -> AnyElement {
        let count = self.rows.len();
        let mut container = view().flex_col().w_full().overflow_hidden();

        if self.contained {
            container = container
                .rounded(move || theme().radii.lg)
                .bg(move || theme().colors.surface_raised)
                .border_1()
                .border_color(move || theme().colors.border)
                .shadow(Theme::card_shadows());
        } else {
            container = container
                .border_t_1()
                .border_b_1()
                .border_color(move || theme().colors.border);
        }

        let pad_x = if self.contained { 16.0 } else { 4.0 };

        for (idx, item) in self.rows.into_iter().enumerate() {
            let a11y = item.title.clone();
            let mut left_copy = view().flex_col().gap(px(2.0)).child(
                text(item.title)
                    .text_size(px(13.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().colors.on_surface),
            );
            if let Some(sub) = item.subtitle {
                left_copy = left_copy.child(
                    text(sub)
                        .text_size(px(12.0))
                        .text_color(move || theme().colors.on_surface_secondary),
                );
            }

            let mut left = view().flex_row().items_center().gap(px(12.0)).flex_1();
            if let Some(lead) = item.leading {
                left = left.child(lead);
            }
            left = left.child(left_copy);

            let row_el = if let Some(cb) = item.on_press {
                let mut btn = nsh_base::button()
                    .accessibility_label(Some(a11y))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .gap(px(16.0))
                    .px(px(pad_x))
                    .py(px(12.0))
                    .cursor(Cursor::Pointer)
                    .transition_colors()
                    .duration(move || theme().motion.state_change_ms)
                    .hover(|s| s.bg(move || theme().colors.surface_hover))
                    .focus_visible(|s| s.bg(move || theme().colors.surface_hover))
                    .on_press(move || cb())
                    .child(left);
                if let Some(trail) = item.trailing {
                    btn = btn.child(trail);
                }
                if idx + 1 < count {
                    btn = btn
                        .border_b_1()
                        .border_color(move || theme().colors.border_subtle);
                }
                btn.into_element()
            } else {
                let mut row = view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .gap(px(16.0))
                    .px(px(pad_x))
                    .py(px(12.0))
                    .child(left);
                if let Some(trail) = item.trailing {
                    row = row.child(trail);
                }
                if idx + 1 < count {
                    row = row
                        .border_b_1()
                        .border_color(move || theme().colors.border_subtle);
                }
                row.into_element()
            };

            container = container.child(row_el);
        }

        container.into_element()
    }
}

/// Two-column key-value inspector list with tabular monospace values.
pub struct PropertyList {
    entries: Vec<(SharedString, SharedString)>,
}

impl Default for PropertyList {
    fn default() -> Self {
        Self::new()
    }
}

impl PropertyList {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn entry(mut self, key: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.entries.push((key.into(), value.into()));
        self
    }
}

impl IntoElement for PropertyList {
    fn into_element(self) -> AnyElement {
        let len = self.entries.len();
        let mut list = view()
            .flex_col()
            .w_full()
            .border_t_1()
            .border_b_1()
            .border_color(move || theme().colors.border);

        for (idx, (k, v)) in self.entries.into_iter().enumerate() {
            let mut row = view()
                .flex_row()
                .items_center()
                .justify_between()
                .py(px(9.0))
                .px(px(2.0))
                .child(
                    text(k)
                        .text_size(px(12.0))
                        .text_color(move || theme().colors.on_surface_muted),
                )
                .child(
                    text(v)
                        .text_size(px(12.0))
                        .font_family(move || theme().typography.font_mono)
                        .tabular_nums()
                        .text_color(move || theme().colors.on_surface),
                );
            if idx + 1 < len {
                row = row
                    .border_b_1()
                    .border_color(move || theme().colors.border_subtle);
            }
            list = list.child(row);
        }

        list.into_element()
    }
}