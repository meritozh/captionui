//! Quiet desktop [`AppShell`] with a 228px sunken sidebar, 1px hairline
//! divider, topbar slot, open workspace canvas, and keyboard-accessible
//! [`nsh_base::Button`] navigation items.

use nsh_core::prelude::*;

use crate::badge::{DotTone, StatusDot};
use crate::theme::theme;

/// One navigation entry inside a [`SidebarSection`].
#[derive(Debug, Clone)]
pub struct SidebarItem {
    pub index: usize,
    pub label: SharedString,
    pub count: Option<SharedString>,
    pub dot: Option<DotTone>,
}

impl SidebarItem {
    pub fn new(index: usize, label: impl Into<SharedString>) -> Self {
        Self {
            index,
            label: label.into(),
            count: None,
            dot: None,
        }
    }

    pub fn count(mut self, count: impl Into<SharedString>) -> Self {
        self.count = Some(count.into());
        self
    }

    pub fn dot(mut self, tone: DotTone) -> Self {
        self.dot = Some(tone);
        self
    }
}

/// Grouped section inside the [`AppShell`] sidebar.
#[derive(Debug, Clone)]
pub struct SidebarSection {
    pub title: SharedString,
    pub items: Vec<SidebarItem>,
}

impl SidebarSection {
    pub fn new(title: impl Into<SharedString>, items: Vec<SidebarItem>) -> Self {
        Self {
            title: title.into(),
            items,
        }
    }
}

/// Reusable NSH Monograph desktop application shell.
pub struct AppShell {
    brand: SharedString,
    sections: Vec<SidebarSection>,
    selected: Signal<usize>,
    sidebar_extra: Option<AnyElement>,
    sidebar_footer: Option<AnyElement>,
    topbar_left: Option<AnyElement>,
    topbar_right: Option<AnyElement>,
    content: Option<AnyElement>,
}

impl AppShell {
    pub fn new(brand: impl Into<SharedString>, selected: Signal<usize>) -> Self {
        Self {
            brand: brand.into(),
            sections: Vec::new(),
            selected,
            sidebar_extra: None,
            sidebar_footer: None,
            topbar_left: None,
            topbar_right: None,
            content: None,
        }
    }

    pub fn section(mut self, section: SidebarSection) -> Self {
        self.sections.push(section);
        self
    }

    pub fn sidebar_extra(mut self, el: impl IntoElement) -> Self {
        self.sidebar_extra = Some(el.into_element());
        self
    }

    pub fn sidebar_footer(mut self, el: impl IntoElement) -> Self {
        self.sidebar_footer = Some(el.into_element());
        self
    }

    pub fn topbar_left(mut self, el: impl IntoElement) -> Self {
        self.topbar_left = Some(el.into_element());
        self
    }

    pub fn topbar_right(mut self, el: impl IntoElement) -> Self {
        self.topbar_right = Some(el.into_element());
        self
    }

    pub fn content(mut self, el: impl IntoElement) -> Self {
        self.content = Some(el.into_element());
        self
    }
}

impl IntoElement for AppShell {
    fn into_element(self) -> AnyElement {
        let selected = self.selected;

        let mut nav_col = view().flex_col().gap(px(16.0)).px(px(12.0));
        for sec in self.sections {
            let mut group = view().flex_col().gap(px(2.0)).child(
                view().px(px(10.0)).py(px(6.0)).child(
                    text(sec.title)
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .font_weight(FontWeight::MEDIUM)
                        .letter_spacing(px(1.2))
                        .text_color(move || theme().colors.on_surface_muted),
                ),
            );

            for item in sec.items {
                let idx = item.index;
                let mut row = nsh_base::button()
                    .accessibility_label(Some(item.label.clone()))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .h(px(34.0))
                    .px(px(10.0))
                    .rounded(move || theme().radii.sm)
                    .cursor(Cursor::Pointer)
                    .transition_colors()
                    .duration(move || theme().motion.state_change_ms)
                    .bg(move || {
                        if selected.get() == idx {
                            theme().colors.surface_hover
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .hover(move |s| {
                        s.bg(move || {
                            if selected.get() == idx {
                                theme().colors.surface_hover
                            } else {
                                AdaptiveColor::new(rgba(0x1415180A), rgba(0xF0EFEA0A))
                            }
                        })
                    })
                    .focus_visible(|s| {
                        s.ring(px(2.0))
                            .ring_color(move || theme().colors.accent_halo)
                    })
                    .on_press(move || selected.set(idx))
                    .child(
                        text(item.label)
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

                if let Some(tone) = item.dot {
                    row = row.child(StatusDot::new(tone));
                } else if let Some(count) = item.count {
                    row = row.child(
                        text(count)
                            .text_size(px(11.0))
                            .font_family(move || theme().typography.font_mono)
                            .tabular_nums()
                            .text_color(move || theme().colors.on_surface_muted),
                    );
                }

                group = group.child(row);
            }

            nav_col = nav_col.child(group);
        }

        let mut side_top = view()
            .flex_col()
            .child(
                view()
                    .h(px(46.0))
                    .pl(px(84.0))
                    .pr(px(14.0))
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .child(
                        text(self.brand)
                            .text_size(px(10.0))
                            .font_family(move || theme().typography.font_mono)
                            .letter_spacing(px(1.2))
                            .text_color(move || theme().colors.on_surface_muted),
                    ),
            )
            .child(nav_col);

        if let Some(extra) = self.sidebar_extra {
            side_top = side_top.child(extra);
        }

        let mut sidebar = view()
            .flex_col()
            .justify_between()
            .w(move || theme().spacing.sidebar_width)
            .h_full()
            .bg(move || theme().colors.surface_sunken)
            .border_r_1()
            .border_color(move || theme().colors.border)
            .child(side_top);

        if let Some(footer) = self.sidebar_footer {
            sidebar = sidebar.child(
                view()
                    .p(px(12.0))
                    .border_t_1()
                    .border_color(move || theme().colors.border)
                    .child(footer),
            );
        }

        let mut topbar = view()
            .h(px(46.0))
            .px(px(32.0))
            .flex_row()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(move || theme().colors.border_subtle);

        if let Some(left) = self.topbar_left {
            topbar = topbar.child(left);
        } else {
            topbar = topbar.child(view());
        }
        if let Some(right) = self.topbar_right {
            topbar = topbar.child(right);
        }

        let mut main_col = view().flex_col().flex_1().h_full().child(topbar);
        if let Some(content) = self.content {
            main_col = main_col.child(scroll().flex_1().child(content));
        }

        view()
            .flex_row()
            .w_full()
            .h_full()
            .bg(move || theme().colors.surface)
            .child(sidebar)
            .child(main_col)
            .into_element()
    }
}