//! Interactive multi-pane [`ResizablePanelGroup`] and [`ResizablePanel`] backed
//! by [`nsh_base::ResizablePanelGroup`] and [`nsh_base::ResizablePanel`]
//! (1px architectural hairline handle, tactile hover/drag grip, double-click
//! reset, and keyboard resizing).

use std::rc::Rc;

use nsh_base::{resizable_panel, resizable_panel_group};
use nsh_core::{geometry::Axis, prelude::*};

use crate::theme::theme;

/// One panel child inside a [`ResizablePanelGroup`].
pub struct ResizablePanel {
    size: Option<f32>,
    min_size: f32,
    max_size: Option<f32>,
    fixed: bool,
    visible: bool,
    child: AnyElement,
}

impl ResizablePanel {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            size: None,
            min_size: 100.0,
            max_size: None,
            fixed: false,
            visible: true,
            child: child.into_element(),
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    pub fn min_size(mut self, min_size: f32) -> Self {
        self.min_size = min_size;
        self
    }

    pub fn max_size(mut self, max_size: f32) -> Self {
        self.max_size = Some(max_size);
        self
    }

    pub fn fixed(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

impl IntoElement for ResizablePanel {
    fn into_element(self) -> AnyElement {
        let mut p = resizable_panel()
            .min_size(px(self.min_size))
            .fixed(self.fixed)
            .visible(self.visible)
            .overflow_hidden()
            .child(self.child);
        if let Some(size) = self.size {
            p = p.size(Some(px(size)));
        }
        if let Some(max_size) = self.max_size {
            p = p.max_size(Some(px(max_size)));
        }
        p.into_element()
    }
}

type ResizeHandler = Rc<dyn Fn(&Vec<Points>)>;

/// Horizontal or vertical group of [`ResizablePanel`]s separated by Monograph
/// 1px hairline handles.
pub struct ResizablePanelGroup {
    axis: Axis,
    height: Option<f32>,
    disabled: bool,
    panels: Vec<ResizablePanel>,
    on_resize: Option<ResizeHandler>,
}

impl ResizablePanelGroup {
    pub fn horizontal() -> Self {
        Self {
            axis: Axis::Horizontal,
            height: None,
            disabled: false,
            panels: Vec::new(),
            on_resize: None,
        }
    }

    pub fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
            height: None,
            disabled: false,
            panels: Vec::new(),
            on_resize: None,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn panel(mut self, panel: ResizablePanel) -> Self {
        self.panels.push(panel);
        self
    }

    pub fn on_resize(mut self, handler: impl Fn(&Vec<Points>) + 'static) -> Self {
        self.on_resize = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for ResizablePanelGroup {
    fn into_element(self) -> AnyElement {
        let mut group = resizable_panel_group()
            .axis(self.axis)
            .disabled(self.disabled)
            .handle_accessibility_label(Some(SharedString::new_static("调整面板尺寸")))
            .handle_style(|s| {
                s.bg(move || theme().colors.border)
                    .transition_colors()
                    .duration(move || theme().motion.state_change_ms)
            })
            .handle_thumb_style(|s| {
                s.w(px(3.0))
                    .h(px(22.0))
                    .rounded(px(9999.0))
                    .bg(move || theme().colors.border_control)
            })
            .w_full()
            .overflow_hidden()
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border);

        if let Some(h) = self.height {
            group = group.h(px(h));
        } else {
            group = group.h_full();
        }
        if let Some(cb) = self.on_resize {
            group = group.on_resize(move |sizes: &Vec<Points>| cb(sizes));
        }
        for panel in self.panels {
            group = group.child(panel);
        }

        group.into_element()
    }
}