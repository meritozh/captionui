//! Monochrome everyday controls powered by `nsh-base` headless primitives:
//! [`Checkbox`], [`Switch`], [`Tabs`], and [`Segmented`].

use nsh_core::{geometry::Axis, prelude::*};
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::{Theme, theme};

/// A 16px `4px`-radius monochrome checkbox backed by [`nsh_base::Checkbox`].
pub struct Checkbox {
    checked: Signal<bool>,
    label: Option<SharedString>,
    disabled: bool,
}

impl Checkbox {
    pub fn new(checked: Signal<bool>) -> Self {
        Self {
            checked,
            label: None,
            disabled: false,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl IntoElement for Checkbox {
    fn into_element(self) -> AnyElement {
        let checked = self.checked;
        let disabled = self.disabled;

        let mut el = nsh_base::checkbox()
            .checked(move || checked.get())
            .disabled(disabled)
            .indicator_style(move |s| {
                s.w(px(16.0))
                    .h(px(16.0))
                    .rounded(move || theme().radii.xs)
                    .border_1()
                    .items_center()
                    .justify_center()
                    .transition_colors()
                    .duration(move || theme().motion.state_change_ms)
                    .bg(move || {
                        let c = theme().colors;
                        if checked.get() {
                            c.ink_action
                        } else if dark() {
                            c.surface_sunken
                        } else {
                            c.surface_raised
                        }
                    })
                    .border_color(move || {
                        let c = theme().colors;
                        if checked.get() {
                            c.ink_action
                        } else {
                            c.border_control
                        }
                    })
            })
            .indicator(when(
                move || checked.get(),
                || {
                    icon(Lucide::Check)
                        .size(px(11.0))
                        .text_color(move || theme().colors.on_ink_action)
                        .into_element()
                },
            ))
            .on_change(move |next: &bool| checked.set(*next))
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            });

        if let Some(label) = self.label {
            el = el.accessibility_label(Some(label.clone())).child(
                text(label)
                    .text_size(px(13.0))
                    .text_color(move || {
                        let c = theme().colors;
                        if disabled {
                            c.on_surface_muted
                        } else {
                            c.on_surface
                        }
                    }),
            );
        }

        if disabled {
            el = el.opacity(0.45);
        } else {
            el = el.focus_visible(|s| {
                s.rounded(px(6.0))
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            });
        }

        el.into_element()
    }
}

/// A 32x18px pill monochrome toggle switch backed by [`nsh_base::Switch`]
/// with smooth 140ms thumb glide.
pub struct Switch {
    checked: Signal<bool>,
    label: Option<SharedString>,
    disabled: bool,
}

impl Switch {
    pub fn new(checked: Signal<bool>) -> Self {
        Self {
            checked,
            label: None,
            disabled: false,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl IntoElement for Switch {
    fn into_element(self) -> AnyElement {
        let checked = self.checked;
        let disabled = self.disabled;

        let mut el = nsh_base::switch()
            .checked(move || checked.get())
            .disabled(disabled)
            .track_style(move |s| {
                s.w(px(32.0))
                    .h(px(18.0))
                    .p(px(2.0))
                    .rounded(px(9999.0))
                    .flex_row()
                    .items_center()
                    .transition_colors()
                    .duration(move || theme().motion.state_change_ms)
                    .bg(move || {
                        let c = theme().colors;
                        if checked.get() {
                            c.ink_action
                        } else {
                            c.border_control
                        }
                    })
            })
            .thumb_style(move |s| {
                s.w(px(14.0))
                    .h(px(14.0))
                    .rounded(px(9999.0))
                    .transition_transform()
                    .duration(move || theme().motion.state_change_ms + 30.0)
                    .ease_bezier(0.16, 1.0, 0.3, 1.0)
                    .translate_x(move || if checked.get() { px(14.0) } else { px(0.0) })
                    .bg(move || {
                        let c = theme().colors;
                        if checked.get() {
                            c.on_ink_action
                        } else {
                            c.surface_raised
                        }
                    })
            })
            .on_change(move |next: &bool| checked.set(*next))
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            });

        if let Some(label) = self.label {
            el = el.accessibility_label(Some(label.clone())).child(
                text(label)
                    .text_size(px(13.0))
                    .text_color(move || {
                        let c = theme().colors;
                        if disabled {
                            c.on_surface_muted
                        } else {
                            c.on_surface
                        }
                    }),
            );
        }

        if disabled {
            el = el.opacity(0.45);
        } else {
            el = el.focus_visible(|s| {
                s.rounded(px(6.0))
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            });
        }

        el.into_element()
    }
}

/// One tab entry for [`Tabs`] or [`Segmented`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabItem {
    pub id: SharedString,
    pub label: SharedString,
}

impl TabItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Quiet underline tabs backed by [`nsh_base::Tabs`] with native spring
/// `View::follow` indicator and WAI-ARIA Left/Right/Home/End keyboard navigation.
pub struct Tabs {
    items: Vec<TabItem>,
    selected: Signal<usize>,
}

impl Tabs {
    pub fn new(items: Vec<TabItem>, selected: Signal<usize>) -> Self {
        Self { items, selected }
    }
}

impl IntoElement for Tabs {
    fn into_element(self) -> AnyElement {
        let selected = self.selected;

        let mut bar = nsh_base::tabs()
            .orientation(Some(Axis::Horizontal))
            .indicator_style(|s| {
                s.bottom(px(-1.0))
                    .h(px(1.5))
                    .bg(move || theme().colors.ink_action)
            })
            .relative()
            .flex_row()
            .items_center()
            .gap(px(22.0))
            .border_b_1()
            .border_color(move || theme().colors.border);

        for (idx, item) in self.items.into_iter().enumerate() {
            bar = bar.child(
                nsh_base::tab()
                    .selected(move || selected.get() == idx)
                    .accessibility_label(Some(item.label.clone()))
                    .on_press(move |_: &()| selected.set(idx))
                    .py(px(8.0))
                    .cursor(Cursor::Pointer)
                    .child(
                        text(item.label)
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap()
                            .text_color(move || {
                                let c = theme().colors;
                                if selected.get() == idx {
                                    c.on_surface
                                } else {
                                    c.on_surface_muted
                                }
                            }),
                    ),
            );
        }

        bar.into_element()
    }
}

/// Concentric segmented switcher backed by [`nsh_base::Tabs`] (`4px` native
/// spring `View::follow` lifted thumb nested inside `6px` tray).
pub struct Segmented {
    items: Vec<TabItem>,
    selected: Signal<usize>,
}

impl Segmented {
    pub fn new(items: Vec<TabItem>, selected: Signal<usize>) -> Self {
        Self { items, selected }
    }
}

impl IntoElement for Segmented {
    fn into_element(self) -> AnyElement {
        let selected = self.selected;

        let mut tray = nsh_base::tabs()
            .orientation(Some(Axis::Horizontal))
            .indicator_style(|s| {
                s.top(px(2.0))
                    .bottom(px(2.0))
                    .rounded(move || theme().radii.xs)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(Theme::card_shadows())
            })
            .relative()
            .flex_row()
            .items_center()
            .gap(px(2.0))
            .p(px(2.0))
            .rounded(move || theme().radii.sm)
            .bg(move || theme().colors.surface_sunken)
            .border_1()
            .border_color(move || theme().colors.border);

        for (idx, item) in self.items.into_iter().enumerate() {
            tray = tray.child(
                nsh_base::tab()
                    .selected(move || selected.get() == idx)
                    .accessibility_label(Some(item.label.clone()))
                    .on_press(move |_: &()| selected.set(idx))
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded(move || theme().radii.xs)
                    .cursor(Cursor::Pointer)
                    .child(
                        text(item.label)
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap()
                            .text_color(move || {
                                let c = theme().colors;
                                if selected.get() == idx {
                                    c.on_surface
                                } else {
                                    c.on_surface_secondary
                                }
                            }),
                    ),
            );
        }

        tray.into_element()
    }
}