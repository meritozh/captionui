//! Interactive horizontal [`SplitPane`] powered by [`nsh_base::ResizeHandle`]
//! (`1px` visual hairline, `9pt` touch/mouse band, `Cursor::ColResize`, live
//! reactive split ratio).

use nsh_base::{HandleEdge, ResizeHandleState};
use nsh_core::{geometry::Axis, prelude::*};

use crate::theme::theme;

/// Two-pane horizontal split view with draggable 1px hairline handle.
pub struct SplitPane {
    ratio: Signal<f32>,
    min_ratio: f32,
    max_ratio: f32,
    height: Option<f32>,
    left: AnyElement,
    right: AnyElement,
}

impl SplitPane {
    pub fn new(ratio: Signal<f32>, left: impl IntoElement, right: impl IntoElement) -> Self {
        Self {
            ratio,
            min_ratio: 0.2,
            max_ratio: 0.8,
            height: None,
            left: left.into_element(),
            right: right.into_element(),
        }
    }

    pub fn bounds(mut self, min_ratio: f32, max_ratio: f32) -> Self {
        self.min_ratio = min_ratio.clamp(0.1, 0.45);
        self.max_ratio = max_ratio.clamp(0.55, 0.9);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
}

impl IntoElement for SplitPane {
    fn into_element(self) -> AnyElement {
        let ratio = self.ratio;
        let min_r = self.min_ratio;
        let max_r = self.max_ratio;
        let total_width = signal(640.0f32);
        let drag_start_ratio = signal(ratio.get_untracked().clamp(min_r, max_r));
        let handle_state = signal(ResizeHandleState::Idle);

        let left_pane = view()
            .relative()
            .h_full()
            .overflow_hidden()
            .w(move || relative(ratio.get().clamp(min_r, max_r)))
            .child(self.left)
            .child(
                nsh_base::resize_handle()
                    .axis(Axis::Horizontal)
                    .edge(Some(HandleEdge::Trailing))
                    .accessibility_label(Some("Split pane divider".into()))
                    .on_drag_start(move |_: &()| {
                        drag_start_ratio.set(ratio.get_untracked().clamp(min_r, max_r));
                    })
                    .on_drag_move(move |offset: &Points| {
                        let w = total_width.get_untracked().max(1.0);
                        let next = (drag_start_ratio.get_untracked() + offset.0 / w)
                            .clamp(min_r, max_r);
                        ratio.set(next);
                    })
                    .on_state_change(move |st: &ResizeHandleState| {
                        handle_state.set(*st);
                    })
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .right(px(0.0))
                            .w(move || match handle_state.get() {
                                ResizeHandleState::Pressed | ResizeHandleState::Dragging => px(2.0),
                                _ => px(1.0),
                            })
                            .bg(move || {
                                let c = theme().colors;
                                match handle_state.get() {
                                    ResizeHandleState::Pressed | ResizeHandleState::Dragging => {
                                        c.accent_text
                                    }
                                    ResizeHandleState::Hovered => c.border_control,
                                    ResizeHandleState::Idle => c.border,
                                }
                            }),
                    ),
            );

        let right_pane = view()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .child(self.right);

        let mut root = view()
            .flex_row()
            .w_full()
            .overflow_hidden()
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .on_layout(move |frame: &Bounds<Points>| {
                if frame.size.width.0 > 0.0 {
                    total_width.set(frame.size.width.0);
                }
            })
            .child(left_pane)
            .child(right_pane);

        if let Some(h) = self.height {
            root = root.h(px(h));
        }

        root.into_element()
    }
}