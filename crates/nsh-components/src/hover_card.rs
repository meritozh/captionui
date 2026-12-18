//! Anchored [`HoverCard`] preview overlay backed by [`nsh_base::HoverCard`]
//! (`10px` raised surface + machined rim + smooth enter/exit transitions and
//! pointer hover bridge delays).

use std::rc::Rc;

use nsh_base::hover_card;
use nsh_core::prelude::*;

use crate::theme::theme;

fn hover_shadows() -> [BoxShadow; 2] {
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
            offset_y: px(10.0),
            blur: px(28.0),
            spread: px(0.0),
            color: rgba(0x14151822).to_packed(),
            inset: false,
        },
    ]
}

/// Floating preview card shown while hovering its trigger.
pub struct HoverCard {
    trigger: AnyElement,
    content: Rc<dyn Fn() -> AnyElement>,
    width: f32,
}

impl HoverCard {
    pub fn new<E: IntoElement>(
        trigger: impl IntoElement,
        content: impl Fn() -> E + 'static,
    ) -> Self {
        Self {
            trigger: trigger.into_element(),
            content: Rc::new(move || content().into_element()),
            width: 280.0,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl IntoElement for HoverCard {
    fn into_element(self) -> AnyElement {
        let width = self.width;
        let content = (self.content)();

        hover_card()
            .open_delay(180.0)
            .close_delay(150.0)
            .offset(px(8.0))
            .trigger(self.trigger)
            .popup_style(move |s| {
                s.w(px(width))
                    .p(px(16.0))
                    .rounded(move || theme().radii.lg)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(hover_shadows())
                    .opacity(1.0)
                    .scale(1.0)
                    .translate_y(px(0.0))
                    .transition_all()
                    .duration(move || theme().motion.popover_enter_ms)
            })
            .popup_starting_style(|s| s.opacity(0.0).scale(0.97).translate_y(px(4.0)))
            .popup_ending_style(|s| {
                s.opacity(0.0)
                    .scale(0.97)
                    .translate_y(px(4.0))
                    .duration(move || theme().motion.state_change_ms)
            })
            .child(content)
            .into_element()
    }
}