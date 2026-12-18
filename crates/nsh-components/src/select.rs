//! Precision dropdown [`Select`] backed by [`nsh_base::Select`] with a 36px
//! `6px`-radius combobox trigger, concentric `10px` floating menu (`6px` items
//! + `4px` padding), keyboard arrow/typeahead navigation, and `PopupPresence`
//! enter/exit choreography.

use std::rc::Rc;

use nsh_base::{SelectEntry, SelectEvent, SelectItem, SelectValue, select};
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::badge::{DotTone, StatusDot};
use crate::theme::theme;

/// One selectable option inside a [`Select`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectOption {
    pub value: SharedString,
    pub label: SharedString,
    pub hint: Option<SharedString>,
}

impl SelectOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            hint: None,
        }
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

fn dropdown_shadows() -> [BoxShadow; 2] {
    [
        BoxShadow {
            offset_x: px(0.0),
            offset_y: px(1.0),
            blur: px(0.0),
            spread: px(0.0),
            color: rgba(0xFFFFFF18).to_packed(),
            inset: true,
        },
        BoxShadow {
            offset_x: px(0.0),
            offset_y: px(10.0),
            blur: px(28.0),
            spread: px(0.0),
            color: rgba(0x14151822).to_packed(),
            inset: false,
        },
    ]
}

/// Styled dropdown selector bound to a reactive `Signal<usize>` option index.
pub struct Select {
    options: Vec<SelectOption>,
    selected: Signal<usize>,
    label: Option<SharedString>,
    placeholder: SharedString,
    disabled: bool,
    width: Option<f32>,
    on_change: Option<Rc<dyn Fn(usize)>>,
}

impl Select {
    pub fn new(options: Vec<SelectOption>, selected: Signal<usize>) -> Self {
        Self {
            options,
            selected,
            label: None,
            placeholder: SharedString::new_static("请选择..."),
            disabled: false,
            width: None,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Select {
    fn into_element(self) -> AnyElement {
        let options = Rc::new(self.options);
        let selected = self.selected;
        let placeholder = self.placeholder;
        let disabled = self.disabled;
        let on_change = self.on_change;
        let a11y_label = self.label.clone();

        let open = signal(false);

        let items: Vec<SelectItem> = options
            .iter()
            .enumerate()
            .map(|(idx, opt)| SelectItem::new(idx.to_string(), opt.label.clone()))
            .collect();
        let option_count = items.len();

        let mut outer = view().flex_col().gap(px(6.0));
        outer = match self.width {
            Some(w) => outer.w(px(w)),
            None => outer.w_full(),
        };

        if let Some(label) = self.label {
            outer = outer.child(
                text(label)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().colors.on_surface),
            );
        }

        let options_for_trigger = options.clone();
        let placeholder_for_trigger = placeholder.clone();

        let mut trigger = view()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .h(px(36.0))
            .px(px(12.0))
            .gap(px(8.0))
            .rounded(move || theme().radii.sm)
            .border_1()
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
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
                } else if open.get() {
                    c.accent_text
                } else {
                    c.border_control
                }
            })
            .child(
                text(move || {
                    options_for_trigger
                        .get(selected.get())
                        .map(|o| o.label.clone())
                        .unwrap_or_else(|| placeholder_for_trigger.clone())
                })
                .text_size(px(13.0))
                .text_color(move || {
                    let c = theme().colors;
                    if disabled {
                        c.on_surface_muted
                    } else {
                        c.on_surface
                    }
                }),
            )
            .child(
                icon(move || {
                    if open.get() {
                        Lucide::ChevronUp
                    } else {
                        Lucide::ChevronDown
                    }
                })
                .size(px(14.0))
                .text_color(move || theme().colors.on_surface_muted),
            );

        if !disabled {
            trigger = trigger.focus_visible(|s| {
                s.border_color(move || theme().colors.accent_text)
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            });
        } else {
            trigger = trigger.opacity(0.42);
        }

        let options_for_items = options.clone();
        let sel_el = select()
            .items(items)
            .value(move || {
                let idx = selected.get();
                if idx < option_count {
                    SelectValue::Controlled(Some(SharedString::from(idx.to_string())))
                } else {
                    SelectValue::Controlled(None)
                }
            })
            .on_change(move |val: &Option<SharedString>| {
                if let Some(id) = val
                    && let Ok(idx) = id.parse::<usize>()
                {
                    selected.set(idx);
                    if let Some(cb) = &on_change {
                        cb(idx);
                    }
                }
            })
            .open(move || Some(open.get()))
            .on_open_change(move |ev: &SelectEvent| {
                if let SelectEvent::OpenChange(next, _) = *ev {
                    open.set(next);
                }
            })
            .placeholder(Some(placeholder))
            .disabled(disabled)
            .accessibility_label(a11y_label)
            .cover(Some(false))
            .offset(px(6.0))
            .trigger(trigger)
            .popup_style(|s| {
                s.min_w(px(180.0))
                    .p(px(4.0))
                    .rounded(move || theme().radii.lg)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(dropdown_shadows())
                    .opacity(1.0)
                    .scale(1.0)
                    .translate_y(px(0.0))
                    .transition_all()
                    .duration(move || theme().motion.popover_enter_ms)
            })
            .popup_starting_style(|s| s.opacity(0.0).scale(0.97).translate_y(px(-4.0)))
            .popup_ending_style(|s| {
                s.opacity(0.0)
                    .scale(0.97)
                    .translate_y(px(-4.0))
                    .duration(move || theme().motion.state_change_ms)
            })
            .list_style(|s| s.gap(px(2.0)))
            .item_class(Some(SharedString::new_static("group")))
            .item_style(|s| s.w_full().rounded(move || theme().radii.sm))
            .render_item(move |entry: &SelectEntry| {
                let idx = entry.index as usize;
                let hint = options_for_items
                    .get(idx)
                    .and_then(|o| o.hint.clone());

                let mut left = view().flex_row().items_center().gap(px(8.0)).child(
                    text(entry.title.clone())
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            let c = theme().colors;
                            if selected.get() == idx {
                                c.on_surface
                            } else {
                                c.on_surface_secondary
                            }
                        }),
                );
                if let Some(hint_text) = hint {
                    left = left.child(
                        text(hint_text)
                            .text_size(px(11.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    );
                }

                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .h(px(32.0))
                    .px(px(10.0))
                    .rounded(move || theme().radii.sm)
                    .cursor(Cursor::Pointer)
                    .bg(move || {
                        if selected.get() == idx {
                            if dark() {
                                theme().colors.surface_hover
                            } else {
                                theme().colors.surface_sunken
                            }
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .hover(|s| s.bg(move || theme().colors.surface_hover))
                    .group_focus_visible(|s| s.bg(move || theme().colors.surface_hover))
                    .child(left)
                    .child(when(
                        move || selected.get() == idx,
                        || StatusDot::new(DotTone::Accent).into_element(),
                    ))
            })
            .w_full();

        outer.child(sel_el).into_element()
    }
}