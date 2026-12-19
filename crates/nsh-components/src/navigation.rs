//! Quiet navigation primitives: [`Breadcrumb`], [`Pagination`] (backed by
//! [`nsh_base::Pagination`]), and [`NavigationStack`] / [`NavigationPage`]
//! (backed by [`nsh_base::nav_stack`] / [`nsh_base::nav_page`]).

use std::rc::Rc;

use nsh_base::{PaginationItemKind, PaginationItemState};
use nsh_core::prelude::*;

use crate::theme::theme;

/// One segment inside a [`Breadcrumb`].
pub struct BreadcrumbItem {
    label: SharedString,
    on_press: Option<Rc<dyn Fn()>>,
}

impl BreadcrumbItem {
    pub fn current(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            on_press: None,
        }
    }

    pub fn link(label: impl Into<SharedString>, on_press: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            on_press: Some(Rc::new(on_press)),
        }
    }
}

/// Quiet path trail with `/` hairline separators.
pub struct Breadcrumb {
    items: Vec<BreadcrumbItem>,
}

impl Breadcrumb {
    pub fn new(items: Vec<BreadcrumbItem>) -> Self {
        Self { items }
    }
}

impl IntoElement for Breadcrumb {
    fn into_element(self) -> AnyElement {
        let len = self.items.len();
        let mut row = view()
            .role(AccessibilityRole::Navigation)
            .flex_row()
            .items_center()
            .gap(px(8.0));

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_last = idx + 1 == len;
            let label_el = text(item.label.clone())
                .text_size(px(12.0))
                .font_weight(if is_last {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(move || {
                    let c = theme().colors;
                    if is_last {
                        c.on_surface
                    } else {
                        c.on_surface_muted
                    }
                });

            let seg = if let Some(cb) = item.on_press {
                nsh_base::button()
                    .accessibility_label(Some(item.label))
                    .on_press(move |_: &()| cb())
                    .flex_row()
                    .items_center()
                    .cursor(Cursor::Pointer)
                    .hover(|s| s.opacity(0.75))
                    .focus_visible(|s| {
                        s.rounded(px(4.0))
                            .ring(px(2.0))
                            .ring_color(move || theme().colors.accent_halo)
                    })
                    .child(label_el)
                    .into_element()
            } else {
                view().flex_row().items_center().child(label_el).into_element()
            };

            row = row.child(seg);

            if !is_last {
                row = row.child(
                    text("/")
                        .text_size(px(11.0))
                        .font_family(move || theme().typography.font_mono)
                        .text_color(move || theme().colors.border_control),
                );
            }
        }

        row.into_element()
    }
}

/// Compact `28px` / `4px`-radius monochrome pagination bar backed by
/// [`nsh_base::Pagination`] with tabular counter.
pub struct Pagination {
    page: Signal<usize>,
    total_pages: usize,
}

impl Pagination {
    /// `page` is 1-based (`1..=total_pages`).
    pub fn new(page: Signal<usize>, total_pages: usize) -> Self {
        Self {
            page,
            total_pages: total_pages.max(1),
        }
    }
}

impl IntoElement for Pagination {
    fn into_element(self) -> AnyElement {
        let page = self.page;
        let total = self.total_pages;

        let pager = nsh_base::pagination()
            .page(move || page.get().clamp(1, total) as u32)
            .total_pages(total as u32)
            .visible_pages(7)
            .previous_accessibility_label(Some("上一页".into()))
            .next_accessibility_label(Some("下一页".into()))
            .on_change(move |next_page: &u32| page.set(*next_page as usize))
            .render_item(|state: &PaginationItemState| {
                let current = state.current;
                let disabled = state.disabled;
                match state.kind {
                    PaginationItemKind::Previous | PaginationItemKind::Next => {
                        let label = if state.kind == PaginationItemKind::Previous {
                            "上一页"
                        } else {
                            "下一页"
                        };
                        view()
                            .h(px(28.0))
                            .px(px(10.0))
                            .rounded(move || theme().radii.xs)
                            .border_1()
                            .items_center()
                            .justify_center()
                            .cursor(if disabled {
                                Cursor::NotAllowed
                            } else {
                                Cursor::Pointer
                            })
                            .bg(move || theme().colors.surface_raised)
                            .border_color(move || theme().colors.border)
                            .when(!disabled, |v| {
                                v.hover(|s| s.bg(move || theme().colors.surface_hover))
                            })
                            .child(
                                text(label)
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(move || {
                                        let c = theme().colors;
                                        if disabled {
                                            c.on_surface_muted
                                        } else {
                                            c.on_surface
                                        }
                                    }),
                            )
                            .into_element()
                    }
                    PaginationItemKind::Ellipsis => view()
                        .w(px(24.0))
                        .h(px(28.0))
                        .items_center()
                        .justify_center()
                        .child(
                            text("…")
                                .text_size(px(12.0))
                                .font_family(move || theme().typography.font_mono)
                                .text_color(move || theme().colors.on_surface_muted),
                        )
                        .into_element(),
                    PaginationItemKind::Page => {
                        let p = state.page;
                        view()
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(move || theme().radii.xs)
                            .border_1()
                            .items_center()
                            .justify_center()
                            .cursor(Cursor::Pointer)
                            .bg(move || {
                                if current {
                                    theme().colors.ink_action
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .border_color(move || {
                                if current {
                                    theme().colors.ink_action
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .hover(move |s| {
                                s.bg(move || {
                                    if current {
                                        theme().colors.ink_action
                                    } else {
                                        theme().colors.surface_hover
                                    }
                                })
                            })
                            .child(
                                text(SharedString::from(p.to_string()))
                                    .text_size(px(12.0))
                                    .font_family(move || theme().typography.font_mono)
                                    .tabular_nums()
                                    .text_color(move || {
                                        let c = theme().colors;
                                        if current {
                                            c.on_ink_action
                                        } else {
                                            c.on_surface_secondary
                                        }
                                    }),
                            )
                            .into_element()
                    }
                }
            })
            .flex_row()
            .items_center()
            .gap(px(4.0));

        view()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .child(pager)
            .child(
                text(move || SharedString::from(format!("PAGE {} / {}", page.get(), total)))
                    .text_size(px(11.0))
                    .font_family(move || theme().typography.font_mono)
                    .letter_spacing(px(0.8))
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface_muted),
            )
            .into_element()
    }
}

/// Monograph navigation page backed by [`nsh_base::nav_page`].
pub struct NavigationPage {
    title: Option<SharedString>,
    child: AnyElement,
}

impl NavigationPage {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            title: None,
            child: child.into_element(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl IntoElement for NavigationPage {
    fn into_element(self) -> AnyElement {
        let mut page = nsh_base::nav_page()
            .w_full()
            .h_full()
            .bg(move || theme().colors.surface)
            .child(self.child);
        if let Some(title) = self.title {
            page = page.title(title);
        }
        page.into_element()
    }
}

/// Monograph navigation stack backed by [`nsh_base::nav_stack`].
pub struct NavigationStack {
    pages: Vec<NavigationPage>,
}

impl Default for NavigationStack {
    fn default() -> Self {
        Self::new()
    }
}

impl NavigationStack {
    pub fn new() -> Self {
        Self { pages: Vec::new() }
    }

    pub fn page(mut self, page: NavigationPage) -> Self {
        self.pages.push(page);
        self
    }
}

impl IntoElement for NavigationStack {
    fn into_element(self) -> AnyElement {
        let mut stack = nsh_base::nav_stack()
            .w_full()
            .h_full()
            .bg(move || theme().colors.surface);
        for page in self.pages {
            stack = stack.child(page);
        }
        stack.into_element()
    }
}