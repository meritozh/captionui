//! Pointer-anchored right-click [`ContextMenu`] backed by
//! [`nsh_base::ContextMenu`], [`nsh_base::MenuItem`], and [`nsh_base::MenuSeparator`]
//! (concentric `10px` tray, keyboard roving focus, typeahead, and Escape dismissal).

use nsh_base::{MenuPresentation, context_menu, menu_item, menu_separator};
use nsh_core::prelude::*;

use crate::overlay::MenuItem;
use crate::theme::theme;

fn ctx_shadows() -> [BoxShadow; 2] {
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
            offset_y: px(12.0),
            blur: px(32.0),
            spread: px(0.0),
            color: rgba(0x14151828).to_packed(),
            inset: false,
        },
    ]
}

/// Wraps any target element and shows a concentric right-click menu at pointer.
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
            .popup_style(|s| {
                s.flex_col()
                    .w(px(236.0))
                    .p(px(4.0))
                    .gap(px(2.0))
                    .rounded(move || theme().radii.lg)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(ctx_shadows())
                    .opacity(1.0)
                    .scale(1.0)
                    .transition_all()
                    .duration(move || theme().motion.popover_enter_ms)
            })
            .popup_starting_style(|s| s.opacity(0.0).scale(0.97))
            .popup_ending_style(|s| {
                s.opacity(0.0)
                    .scale(0.97)
                    .duration(move || theme().motion.state_change_ms)
            });

        for item in self.items {
            match item {
                MenuItem::Separator => {
                    cm = cm.child(
                        menu_separator()
                            .h(px(1.0))
                            .mx(px(6.0))
                            .my(px(4.0))
                            .bg(move || theme().colors.border_subtle),
                    );
                }
                MenuItem::Action {
                    label,
                    shortcut,
                    destructive,
                    on_select,
                } => {
                    let mut row = menu_item()
                        .destructive(destructive)
                        .accessibility_label(Some(label.clone()))
                        .on_select(move || on_select())
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .h(px(32.0))
                        .px(px(10.0))
                        .rounded(move || theme().radii.sm)
                        .cursor(Cursor::Pointer)
                        .hover(|s| s.bg(move || theme().colors.surface_sunken))
                        .focus(|s| s.bg(move || theme().colors.surface_sunken))
                        .child(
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

                    if let Some(sc) = shortcut {
                        row = row.child(
                            text(sc)
                                .text_size(px(11.0))
                                .font_family(move || theme().typography.font_mono)
                                .text_color(move || theme().colors.on_surface_muted),
                        );
                    }
                    cm = cm.child(row);
                }
            }
        }

        cm.into_element()
    }
}