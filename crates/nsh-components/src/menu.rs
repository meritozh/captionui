//! Unified Monograph menu family backed by [`nsh_base::Menu`],
//! [`nsh_base::Submenu`], [`nsh_base::ContextMenu`], [`nsh_base::MenuButton`],
//! [`nsh_base::MenuBar`], [`nsh_base::MenuItem`], and [`nsh_base::MenuSeparator`].
//!
//! Concentric `6px + 4px = 10px` trays, full WAI-ARIA arrow roving, typeahead,
//! nested submenus, checkable items, and Escape dismissal.

use std::rc::Rc;

use nsh_base::{
    MenuButtonItem, MenuEvent, MenuPresentation, context_menu, menu, menu_bar, menu_button,
    menu_item, menu_separator, submenu,
};
use nsh_core::{element::StyleRefinement, prelude::*};
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::{Theme, theme};

/// One item inside a [`Menu`] or [`ContextMenu`].
pub enum MenuItem {
    Action {
        label: SharedString,
        shortcut: Option<SharedString>,
        destructive: bool,
        disabled: bool,
        checked: Option<Signal<bool>>,
        on_select: Rc<dyn Fn()>,
    },
    Submenu {
        label: SharedString,
        disabled: bool,
        items: Vec<MenuItem>,
    },
    Separator,
}

impl MenuItem {
    pub fn action(label: impl Into<SharedString>, on_select: impl Fn() + 'static) -> Self {
        Self::Action {
            label: label.into(),
            shortcut: None,
            destructive: false,
            disabled: false,
            checked: None,
            on_select: Rc::new(on_select),
        }
    }

    pub fn checkbox(label: impl Into<SharedString>, checked: Signal<bool>) -> Self {
        Self::Action {
            label: label.into(),
            shortcut: None,
            destructive: false,
            disabled: false,
            checked: Some(checked),
            on_select: Rc::new(move || checked.set(!checked.get_untracked())),
        }
    }

    pub fn submenu(label: impl Into<SharedString>, items: Vec<MenuItem>) -> Self {
        Self::Submenu {
            label: label.into(),
            disabled: false,
            items,
        }
    }

    pub fn separator() -> Self {
        Self::Separator
    }

    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        if let Self::Action { shortcut, .. } = &mut self {
            *shortcut = Some(key.into());
        }
        self
    }

    pub fn destructive(mut self) -> Self {
        if let Self::Action { destructive, .. } = &mut self {
            *destructive = true;
        }
        self
    }

    pub fn disabled(mut self, is_disabled: bool) -> Self {
        match &mut self {
            Self::Action { disabled, .. } | Self::Submenu { disabled, .. } => {
                *disabled = is_disabled;
            }
            Self::Separator => {}
        }
        self
    }
}

fn menu_popup_style(s: StyleRefinement) -> StyleRefinement {
    s.flex_col()
        .w(px(236.0))
        .p(px(4.0))
        .gap(px(2.0))
        .rounded(move || theme().radii.lg)
        .bg(move || theme().colors.surface_raised)
        .border_1()
        .border_color(move || theme().colors.border)
        .shadow(Theme::floating_shadows())
        .opacity(1.0)
        .scale(1.0)
        .transition_all()
        .duration(move || theme().motion.popover_enter_ms)
}

fn render_menu_items(items: Vec<MenuItem>) -> Vec<AnyElement> {
    items
        .into_iter()
        .map(|item| match item {
            MenuItem::Separator => menu_separator()
                .h(px(1.0))
                .mx(px(6.0))
                .my(px(4.0))
                .bg(move || theme().colors.border_subtle)
                .into_element(),
            MenuItem::Submenu {
                label,
                disabled,
                items: children,
            } => {
                let trigger = menu_item()
                    .disabled(disabled)
                    .accessibility_label(Some(label.clone()))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .h(px(30.0))
                    .px(px(10.0))
                    .rounded(move || theme().radii.sm)
                    .cursor(if disabled {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    })
                    .when(disabled, |v| v.opacity(0.42))
                    .hover(|s| s.bg(move || theme().colors.surface_hover))
                    .focus(|s| s.bg(move || theme().colors.surface_hover))
                    .child(
                        text(label)
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().colors.on_surface),
                    )
                    .child(
                        icon(Lucide::ChevronRight)
                            .size(px(13.0))
                            .text_color(move || theme().colors.on_surface_muted),
                    );

                let mut sub = submenu()
                    .disabled(disabled)
                    .offset(px(4.0))
                    .trigger(trigger);
                for child in render_menu_items(children) {
                    sub = sub.child(child);
                }
                sub.into_element()
            }
            MenuItem::Action {
                label,
                shortcut,
                destructive,
                disabled,
                checked,
                on_select,
            } => {
                let mut row = menu_item()
                    .disabled(disabled)
                    .accessibility_label(Some(label.clone()))
                    .on_select(move |_: &()| on_select())
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .h(px(30.0))
                    .px(px(10.0))
                    .rounded(move || theme().radii.sm)
                    .cursor(if disabled {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    })
                    .when(disabled, |v| v.opacity(0.42))
                    .hover(|s| s.bg(move || theme().colors.surface_hover))
                    .focus(|s| s.bg(move || theme().colors.surface_hover));

                let mut left = view().flex_row().items_center().gap(px(8.0));
                if let Some(sig) = checked {
                    row = row.checked(move || Some(sig.get())).close_on_select(false);
                    left = left.child(
                        view()
                            .w(px(14.0))
                            .h(px(14.0))
                            .items_center()
                            .justify_center()
                            .child(when(
                                move || sig.get(),
                                || {
                                    icon(Lucide::Check)
                                        .size(px(12.0))
                                        .text_color(move || theme().colors.on_surface)
                                        .into_element()
                                },
                            )),
                    );
                }

                left = left.child(
                    text(label)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            let c = theme().colors;
                            if destructive {
                                c.vermilion
                            } else {
                                c.on_surface
                            }
                        }),
                );

                row = row.child(left);
                if let Some(sc) = shortcut {
                    row = row.child(
                        text(sc)
                            .text_size(px(11.0))
                            .font_family(move || theme().typography.font_mono)
                            .text_color(move || theme().colors.on_surface_muted),
                    );
                }
                row.into_element()
            }
        })
        .collect()
}

/// Trigger-anchored dropdown [`Menu`] backed by [`nsh_base::Menu`].
pub struct Menu {
    trigger: AnyElement,
    items: Vec<MenuItem>,
    open: Option<Signal<bool>>,
    placement: Placement,
    align: Align,
}

impl Menu {
    pub fn new(trigger: impl IntoElement, items: Vec<MenuItem>) -> Self {
        Self {
            trigger: trigger.into_element(),
            items,
            open: None,
            placement: Placement::Bottom,
            align: Align::Start,
        }
    }

    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.open = Some(open);
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
}

impl IntoElement for Menu {
    fn into_element(self) -> AnyElement {
        let mut el = menu()
            .presentation(MenuPresentation::Popover)
            .placement(self.placement)
            .align(self.align)
            .offset(px(6.0))
            .trigger(self.trigger)
            .popup_style(menu_popup_style)
            .popup_starting_style(|s| s.opacity(0.0).scale(0.97).translate_y(px(-4.0)))
            .popup_ending_style(|s| {
                s.opacity(0.0)
                    .scale(0.97)
                    .translate_y(px(-4.0))
                    .duration(move || theme().motion.state_change_ms)
            });

        if let Some(open) = self.open {
            el = el
                .open(move || Some(open.get()))
                .on_open_change(move |ev: &MenuEvent| {
                    if let MenuEvent::OpenChange(next, _) = *ev {
                        open.set(next);
                    }
                });
        }

        for child in render_menu_items(self.items) {
            el = el.child(child);
        }

        el.into_element()
    }
}

/// Pointer-anchored right-click [`ContextMenu`] backed by [`nsh_base::ContextMenu`].
pub struct ContextMenu {
    target: AnyElement,
    items: Vec<MenuItem>,
}

impl ContextMenu {
    pub fn new(target: impl IntoElement, items: Vec<MenuItem>) -> Self {
        Self {
            target: target.into_element(),
            items,
        }
    }
}

impl IntoElement for ContextMenu {
    fn into_element(self) -> AnyElement {
        let mut cm = context_menu()
            .presentation(MenuPresentation::Popover)
            .offset(px(4.0))
            .trigger(self.target)
            .popup_style(menu_popup_style)
            .popup_starting_style(|s| s.opacity(0.0).scale(0.97))
            .popup_ending_style(|s| {
                s.opacity(0.0)
                    .scale(0.97)
                    .duration(move || theme().motion.state_change_ms)
            });

        for child in render_menu_items(self.items) {
            cm = cm.child(child);
        }

        cm.into_element()
    }
}

type MenuSelectHandler = Rc<dyn Fn(&SharedString)>;

/// Native platform popup [`MenuButton`] backed by [`nsh_base::MenuButton`].
pub struct MenuButton {
    label: SharedString,
    title: Option<SharedString>,
    items: Vec<MenuButtonItem>,
    disabled: bool,
    on_select: Option<MenuSelectHandler>,
}

impl MenuButton {
    pub fn new(label: impl Into<SharedString>, items: Vec<MenuButtonItem>) -> Self {
        Self {
            label: label.into(),
            title: None,
            items,
            disabled: false,
            on_select: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&SharedString) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for MenuButton {
    fn into_element(self) -> AnyElement {
        let disabled = self.disabled;
        let label = self.label;
        let mut btn = menu_button()
            .items(self.items)
            .title(self.title)
            .disabled(disabled)
            .accessibility_label(Some(label.clone()))
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .h(px(34.0))
            .px(px(12.0))
            .rounded(move || theme().radii.sm)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows())
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
            .transition_colors()
            .duration(move || theme().motion.state_change_ms);

        if disabled {
            btn = btn.opacity(0.42);
        } else {
            btn = btn
                .hover(|s| {
                    s.bg(move || theme().colors.surface_hover)
                        .border_color(move || theme().colors.border_control)
                })
                .focus_visible(|s| {
                    s.border_color(move || theme().colors.accent_text)
                        .ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                });
        }

        if let Some(cb) = self.on_select {
            btn = btn.on_select(move |id: &SharedString| cb(id));
        }

        btn.child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().colors.on_surface),
        )
        .child(
            icon(Lucide::ChevronDown)
                .size(px(13.0))
                .text_color(move || theme().colors.on_surface_muted),
        )
        .into_element()
    }
}

/// Application menu bar backed by [`nsh_base::MenuBar`] (renders on Windows and
/// Linux inside custom title bars; defers to the system menu bar on macOS).
#[derive(Default)]
pub struct MenuBar;

impl MenuBar {
    pub fn new() -> Self {
        Self
    }
}

impl IntoElement for MenuBar {
    fn into_element(self) -> AnyElement {
        menu_bar()
            .title_class(Some(SharedString::new_static(
                "px-2.5 h-7 rounded-md text-xs font-medium text-foreground hover:bg-accent aria-expanded:bg-accent",
            )))
            .popup_class(Some(SharedString::new_static(
                "w-56 p-1 rounded-lg bg-popover border border-border shadow-lg",
            )))
            .item_class(Some(SharedString::new_static(
                "flex-row items-center justify-between h-7 px-2.5 rounded-md text-xs text-popover-foreground hover:bg-accent focus:bg-accent disabled:opacity-40",
            )))
            .shortcut_class(Some(SharedString::new_static(
                "font-mono text-[11px] text-muted-foreground",
            )))
            .check_class(Some(SharedString::new_static(
                "w-4 text-xs text-foreground",
            )))
            .separator_class(Some(SharedString::new_static(
                "h-px my-1 mx-1.5 bg-border",
            )))
            .flex_row()
            .items_center()
            .gap(px(2.0))
            .into_element()
    }
}