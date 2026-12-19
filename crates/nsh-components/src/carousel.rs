//! Monograph [`Carousel`] composing [`nsh_base::Carousel`],
//! [`nsh_base::CarouselContent`], [`nsh_base::CarouselItem`],
//! [`nsh_base::CarouselPrevious`], [`nsh_base::CarouselNext`],
//! [`nsh_base::CarouselPagination`], and [`nsh_base::CarouselPaginationItem`].

use nsh_base::{
    carousel, carousel_content, carousel_item, carousel_next, carousel_pagination,
    carousel_pagination_item, carousel_previous,
};
use nsh_core::{geometry::Axis, prelude::*};
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::{Theme, theme};

/// Horizontal or vertical snapping slide deck backed by [`nsh_base::Carousel`].
pub struct Carousel {
    index: Signal<u32>,
    slides: Vec<AnyElement>,
    looping: bool,
    axis: Axis,
    height: f32,
    accessibility_label: Option<SharedString>,
}

impl Carousel {
    pub fn new(index: Signal<u32>) -> Self {
        Self {
            index,
            slides: Vec::new(),
            looping: false,
            axis: Axis::Horizontal,
            height: 200.0,
            accessibility_label: None,
        }
    }

    pub fn slide(mut self, slide: impl IntoElement) -> Self {
        self.slides.push(slide.into_element());
        self
    }

    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }

    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(80.0);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl IntoElement for Carousel {
    fn into_element(self) -> AnyElement {
        let index = self.index;
        let count = self.slides.len();
        let height = self.height;

        let mut content = carousel_content().w_full().h(px(height));
        for slide in self.slides {
            content = content.child(
                carousel_item()
                    .w_full()
                    .h(px(height))
                    .flex_none()
                    .child(slide),
            );
        }

        let prev_btn = carousel_previous()
            .accessibility_label(Some(SharedString::new_static("上一张")))
            .w(px(30.0))
            .h(px(30.0))
            .items_center()
            .justify_center()
            .rounded(move || theme().radii.sm)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows())
            .cursor(Cursor::Pointer)
            .hover(|s| s.bg(move || theme().colors.surface_hover))
            .focus_visible(|s| {
                s.border_color(move || theme().colors.accent_text)
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            })
            .child(
                icon(Lucide::ChevronLeft)
                    .size(px(14.0))
                    .text_color(move || theme().colors.on_surface),
            );

        let next_btn = carousel_next()
            .accessibility_label(Some(SharedString::new_static("下一张")))
            .w(px(30.0))
            .h(px(30.0))
            .items_center()
            .justify_center()
            .rounded(move || theme().radii.sm)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows())
            .cursor(Cursor::Pointer)
            .hover(|s| s.bg(move || theme().colors.surface_hover))
            .focus_visible(|s| {
                s.border_color(move || theme().colors.accent_text)
                    .ring(px(3.0))
                    .ring_color(move || theme().colors.accent_halo)
            })
            .child(
                icon(Lucide::ChevronRight)
                    .size(px(14.0))
                    .text_color(move || theme().colors.on_surface),
            );

        let mut dots = carousel_pagination()
            .flex_row()
            .items_center()
            .gap(px(6.0));
        for i in 0..count {
            let i_u32 = i as u32;
            dots = dots.child(
                carousel_pagination_item()
                    .index(i_u32)
                    .accessibility_label(Some(SharedString::from(format!("第 {} 张", i + 1))))
                    .w(move || {
                        if index.get() == i_u32 {
                            px(18.0)
                        } else {
                            px(6.0)
                        }
                    })
                    .h(px(6.0))
                    .rounded(px(9999.0))
                    .cursor(Cursor::Pointer)
                    .transition_all()
                    .duration(move || theme().motion.state_change_ms)
                    .bg(move || {
                        let c = theme().colors;
                        if index.get() == i_u32 {
                            c.ink_action
                        } else {
                            c.border_control
                        }
                    })
                    .focus_visible(|s| {
                        s.ring(px(3.0))
                            .ring_color(move || theme().colors.accent_halo)
                    }),
            );
        }

        let controls = view()
            .flex_row()
            .items_center()
            .justify_between()
            .pt(px(10.0))
            .child(dots)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(prev_btn)
                    .child(next_btn),
            );

        carousel()
            .index(move || Some(index.get()))
            .axis(self.axis)
            .looping(self.looping)
            .accessibility_label(self.accessibility_label)
            .on_change(move |next: &u32| index.set(*next))
            .flex_col()
            .w_full()
            .child(
                view()
                    .w_full()
                    .overflow_hidden()
                    .rounded(move || theme().radii.lg)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .bg(move || theme().colors.surface_raised)
                    .child(content),
            )
            .child(controls)
            .into_element()
    }
}