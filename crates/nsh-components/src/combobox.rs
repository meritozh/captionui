//! Filterable [`Combobox`] backed by [`nsh_base::Combobox`] (`36px / 6px`
//! input shell, concentric `10px` popup list, keyboard filtering, multi-select
//! or single-select, and optional clear affordance).

use nsh_base::{ComboboxEvent, MenuPresentation, SelectEntry, SelectItem, combobox};
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::select::SelectOption;
use crate::theme::{Theme, theme};

/// Searchable dropdown picker backed by [`nsh_base::Combobox`].
pub struct Combobox {
    options: Vec<SelectOption>,
    value: Signal<Vec<SharedString>>,
    multiple: bool,
    cleanable: bool,
    label: Option<SharedString>,
    placeholder: SharedString,
    disabled: bool,
}

impl Combobox {
    pub fn new(options: Vec<SelectOption>, value: Signal<Vec<SharedString>>) -> Self {
        Self {
            options,
            value,
            multiple: false,
            cleanable: true,
            label: None,
            placeholder: SharedString::new_static("搜索或选择..."),
            disabled: false,
        }
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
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
}

impl IntoElement for Combobox {
    fn into_element(self) -> AnyElement {
        let value = self.value;
        let disabled = self.disabled;
        let a11y = self.label.clone();

        let items: Vec<SelectItem> = self
            .options
            .iter()
            .map(|o| SelectItem::new(o.value.clone(), o.label.clone()))
            .collect();

        let mut outer = view().flex_col().gap(px(6.0)).w_full();
        if let Some(label) = self.label {
            outer = outer.child(
                text(label)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().colors.on_surface),
            );
        }

        let control = combobox()
            .items(items)
            .multiple(self.multiple)
            .cleanable(self.cleanable)
            .disabled(disabled)
            .accessibility_label(a11y)
            .placeholder(Some(self.placeholder))
            .presentation(MenuPresentation::Popover)
            .offset(px(6.0))
            .value(move || Some(value.get()))
            .on_change(move |next: &Vec<SharedString>| value.set(next.clone()))
            .on_open_change(move |_: &ComboboxEvent| {})
            .input_style(move |s| {
                s.flex_1()
                    .h_full()
                    .px(px(12.0))
                    .bg(AdaptiveColor::TRANSPARENT)
                    .border(px(0.0))
                    .text_size(px(13.0))
                    .text_color(move || {
                        let c = theme().colors;
                        if disabled {
                            c.on_surface_muted
                        } else {
                            c.on_surface
                        }
                    })
                    .placeholder_color(move || theme().colors.on_surface_muted)
            })
            .clear_button_accessibility_label(Some(SharedString::new_static("清空选项")))
            .clear_button_class(Some(SharedString::new_static("hover:bg-accent")))
            .clear_button_style(|s| {
                s.w(px(24.0))
                    .h(px(24.0))
                    .mr(px(2.0))
                    .items_center()
                    .justify_center()
                    .rounded(move || theme().radii.xs)
                    .cursor(Cursor::Pointer)
            })
            .clear_button(
                icon(Lucide::X)
                    .size(px(12.0))
                    .text_color(move || theme().colors.on_surface_muted),
            )
            .trigger_button(
                view()
                    .w(px(28.0))
                    .h_full()
                    .items_center()
                    .justify_center()
                    .child(
                        icon(Lucide::ChevronsUpDown)
                            .size(px(13.0))
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            )
            .popup_style(|s| {
                s.flex_col()
                    .p(px(4.0))
                    .rounded(move || theme().radii.lg)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(Theme::floating_shadows())
                    .opacity(1.0)
                    .scale(1.0)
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
            .list_style(|s| s.flex_col().gap(px(2.0)).max_h(px(240.0)))
            .item_class(Some(SharedString::new_static(
                "hover:bg-accent focus:bg-accent",
            )))
            .item_style(|s| {
                s.flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .h(px(32.0))
                    .px(px(10.0))
                    .rounded(move || theme().radii.sm)
                    .cursor(Cursor::Pointer)
                    .text_size(px(13.0))
                    .text_color(move || theme().colors.on_surface)
            })
            .render_item(move |entry: &SelectEntry| {
                let item_val = entry.value.clone();
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .child(
                        text(entry.title.clone())
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().colors.on_surface),
                    )
                    .child(when(
                        move || value.with(|vals| vals.iter().any(|v| v == &item_val)),
                        || {
                            icon(Lucide::Check)
                                .size(px(13.0))
                                .text_color(move || theme().colors.accent_text)
                                .into_element()
                        },
                    ))
            })
            .empty(
                view()
                    .py(px(14.0))
                    .items_center()
                    .justify_center()
                    .child(
                        text("无匹配项")
                            .text_size(px(12.0))
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            )
            .flex_row()
            .items_center()
            .w_full()
            .h(px(36.0))
            .rounded(move || theme().radii.sm)
            .border_1()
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
            .when(disabled, |v| v.opacity(0.45))
            .when(!disabled, |v| {
                v.focus_within(|s| {
                    s.border_color(move || theme().colors.accent_text)
                        .ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                })
            });

        outer.child(control).into_element()
    }
}