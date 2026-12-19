//! Quiet hierarchical [`TreeView`] outline powered by [`nsh_base::Tree`]
//! with WAI-ARIA tree navigation, typeahead, crisp chevrons, lifted selection,
//! and single 5px accent dot (no cluttered connector lines).

use std::{collections::HashMap, rc::Rc};

use nsh_base::{SelectValue, TreeEntry, TreeItem};
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::badge::{DotTone, StatusDot};
use crate::theme::theme;

/// One node in a [`TreeView`].
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub id: SharedString,
    pub label: SharedString,
    pub meta: Option<SharedString>,
    pub children: Vec<TreeNode>,
    pub default_expanded: bool,
}

impl TreeNode {
    pub fn leaf(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            meta: None,
            children: Vec::new(),
            default_expanded: false,
        }
    }

    pub fn branch(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        children: Vec<TreeNode>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            meta: None,
            children,
            default_expanded: true,
        }
    }

    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }
}

/// Hierarchical outline tree bound to `selected: Signal<SharedString>`.
pub struct TreeView {
    nodes: Vec<TreeNode>,
    selected: Signal<SharedString>,
}

impl TreeView {
    pub fn new(nodes: Vec<TreeNode>, selected: Signal<SharedString>) -> Self {
        Self { nodes, selected }
    }

    fn convert_nodes(
        nodes: &[TreeNode],
        metas: &mut HashMap<SharedString, SharedString>,
        expanded_ids: &mut Vec<SharedString>,
    ) -> Vec<TreeItem> {
        let mut out = Vec::with_capacity(nodes.len());
        for n in nodes {
            if let Some(m) = &n.meta {
                metas.insert(n.id.clone(), m.clone());
            }
            if !n.children.is_empty() && n.default_expanded {
                expanded_ids.push(n.id.clone());
            }
            let children = Self::convert_nodes(&n.children, metas, expanded_ids);
            out.push(TreeItem::new(n.id.clone(), n.label.clone()).children(children));
        }
        out
    }

    fn count_visible(items: &[TreeItem], expanded: &[SharedString]) -> usize {
        let mut count = 0;
        for item in items {
            count += 1;
            if !item.children.is_empty() && expanded.contains(&item.id) {
                count += Self::count_visible(&item.children, expanded);
            }
        }
        count
    }
}

impl IntoElement for TreeView {
    fn into_element(self) -> AnyElement {
        let selected = self.selected;
        let mut metas = HashMap::new();
        let mut initial_expanded = Vec::new();
        let items = Self::convert_nodes(&self.nodes, &mut metas, &mut initial_expanded);
        let items_for_height = Rc::new(items.clone());
        let metas = Rc::new(metas);
        let expanded = signal(initial_expanded);

        nsh_base::tree()
            .items(items)
            .expanded(move || Some(expanded.get()))
            .on_expanded_change(move |ids: &Vec<SharedString>| expanded.set(ids.clone()))
            .selected(move || SelectValue::Controlled(Some(selected.get())))
            .on_selected_change(move |id: &SharedString| selected.set(id.clone()))
            .reveal(true)
            .list_style(|s| s.p(px(8.0)).gap(px(2.0)))
            .item_style(|s| s.w_full())
            .render_item(move |entry: &TreeEntry| {
                let id_bg = entry.id.clone();
                let id_text = entry.id.clone();
                let id_dot = entry.id.clone();
                let id_exp = entry.id.clone();
                let has_children = entry.folder;
                let indent = 8.0 + (entry.depth as f32) * 16.0;
                let meta = metas.get(&entry.id).cloned();

                let chevron = if has_children {
                    view()
                        .w(px(14.0))
                        .items_center()
                        .justify_center()
                        .child(
                            icon(move || {
                                if expanded.with(|ids| ids.contains(&id_exp)) {
                                    Lucide::ChevronDown
                                } else {
                                    Lucide::ChevronRight
                                }
                            })
                            .size(px(12.0))
                            .text_color(move || theme().colors.on_surface_muted),
                        )
                } else {
                    view().w(px(14.0))
                };

                let mut right = view().flex_row().items_center().gap(px(8.0));
                if let Some(meta_text) = meta {
                    right = right.child(
                        text(meta_text)
                            .text_size(px(11.0))
                            .font_family(move || theme().typography.font_mono)
                            .tabular_nums()
                            .text_color(move || theme().colors.on_surface_muted),
                    );
                }
                right = right.child(when(
                    move || selected.get() == id_dot,
                    || StatusDot::new(DotTone::Accent).into_element(),
                ));

                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .h(px(30.0))
                    .pl(px(indent))
                    .pr(px(10.0))
                    .rounded(move || theme().radii.sm)
                    .cursor(Cursor::Pointer)
                    .bg(move || {
                        if selected.get() == id_bg {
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
                    .focus_visible(|s| {
                        s.ring(px(2.0))
                            .ring_color(move || theme().colors.accent_halo)
                    })
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(chevron)
                            .child(
                                text(entry.label.clone())
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(move || {
                                        let c = theme().colors;
                                        if selected.get() == id_text {
                                            c.on_surface
                                        } else {
                                            c.on_surface_secondary
                                        }
                                    }),
                            ),
                    )
                    .child(right)
            })
            .w_full()
            .h(move || {
                let rows = expanded.with(|ids| Self::count_visible(&items_for_height, ids));
                let inner = if rows == 0 {
                    0.0
                } else {
                    rows as f32 * 30.0 + rows.saturating_sub(1) as f32 * 2.0
                };
                px(inner + 16.0)
            })
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .into_element()
    }
}