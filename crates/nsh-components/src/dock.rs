//! Monograph dockable workspace [`DockArea`] backed by [`nsh_base::DockArea`]
//! (draggable tab groups, split docks, 1px hairline handles, accent drop zone
//! previews, and compact responsive fallback).

use std::rc::Rc;

pub use nsh_base::dock::{
    DockAreaLayout, DockDropIndicator, DockLayout, DockPanel, DockPanelOptions, DockPlacement,
    DockRegion, DockTab,
};
use nsh_base::dock_area;
use nsh_core::prelude::*;

use crate::badge::{DotTone, StatusDot};
use crate::theme::{Theme, theme};

type TabTitleFn = Rc<dyn Fn(&DockTab) -> SharedString>;

/// Dockable IDE / workbench layout backed by [`nsh_base::DockArea`].
pub struct DockArea {
    layout: Signal<DockAreaLayout>,
    locked: bool,
    panels: Vec<DockPanelOptions>,
    height: Option<f32>,
    render_panel: Rc<dyn Fn(&DockPanel) -> AnyElement>,
    tab_title: Option<TabTitleFn>,
}

impl DockArea {
    pub fn new<E: IntoElement>(
        layout: Signal<DockAreaLayout>,
        render_panel: impl Fn(&DockPanel) -> E + 'static,
    ) -> Self {
        Self {
            layout,
            locked: false,
            panels: Vec::new(),
            height: None,
            render_panel: Rc::new(move |p| render_panel(p).into_element()),
            tab_title: None,
        }
    }

    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    pub fn panels(mut self, panels: Vec<DockPanelOptions>) -> Self {
        self.panels = panels;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn tab_title(mut self, resolver: impl Fn(&DockTab) -> SharedString + 'static) -> Self {
        self.tab_title = Some(Rc::new(resolver));
        self
    }
}

impl IntoElement for DockArea {
    fn into_element(self) -> AnyElement {
        let layout = self.layout;
        let render_panel = self.render_panel;
        let tab_title = self.tab_title;

        let mut el = dock_area()
            .layout(move || Some(layout.get()))
            .locked(self.locked)
            .panels(self.panels)
            .on_layout_change(move |next: &DockAreaLayout| layout.set(next.clone()))
            .render_panel(move |panel: &DockPanel| {
                view()
                    .w_full()
                    .h_full()
                    .bg(move || theme().colors.surface)
                    .child(render_panel(panel))
            })
            .render_tab(move |tab: &DockTab| {
                let active = tab.active;
                let label = match &tab_title {
                    Some(f) => f(tab),
                    None => tab.panel.key().clone(),
                };
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(30.0))
                    .px(px(12.0))
                    .cursor(Cursor::Pointer)
                    .border_r_1()
                    .border_color(move || theme().colors.border_subtle)
                    .bg(move || {
                        let c = theme().colors;
                        if active {
                            c.surface_raised
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .when(active, |v| v.child(StatusDot::new(DotTone::Accent).size(5.0)))
                    .child(
                        text(label)
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                let c = theme().colors;
                                if active {
                                    c.on_surface
                                } else {
                                    c.on_surface_secondary
                                }
                            }),
                    )
            })
            .render_drop_indicator(|_: &DockDropIndicator| {
                view()
                    .w_full()
                    .h_full()
                    .rounded(move || theme().radii.sm)
                    .bg(move || theme().colors.accent_halo)
                    .border_1()
                    .border_color(move || theme().colors.accent_text)
            })
            .tab_bar_style(|s| {
                s.flex_row()
                    .items_center()
                    .h(px(31.0))
                    .bg(move || theme().colors.surface_sunken)
                    .border_b_1()
                    .border_color(move || theme().colors.border)
            })
            .handle_style(|s| s.bg(move || theme().colors.border))
            .backdrop_style(|s| s.bg(Theme::scrim()))
            .w_full()
            .overflow_hidden()
            .rounded(move || theme().radii.lg)
            .border_1()
            .border_color(move || theme().colors.border);

        if let Some(h) = self.height {
            el = el.h(px(h));
        } else {
            el = el.h_full();
        }

        el.into_element()
    }
}