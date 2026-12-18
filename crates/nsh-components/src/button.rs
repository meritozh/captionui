//! Precision buttons built on headless [`nsh_base::Button`] and styled with
//! NSH Monograph tokens (proportional `4 / 6 / 8 px` radii, machined top rim,
//! soft 3px focus halo, and automatic `Toolbar` roving keyboard focus).

use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_icon::{Icon, icon};

use crate::theme::theme;

/// Visual role of a [`Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// Quiet everyday primary control (`#141518` light / `#F0EFEA` dark).
    #[default]
    Ink,
    /// Rare focal CTA carrying the swappable mineral accent (Klein Blue default).
    Accent,
    /// Lifted paper surface with crisp 1px hairline and contact shadow.
    Secondary,
    /// Borderless action flush with the canvas.
    Ghost,
    /// Confirmed destructive action in Vermilion.
    Destructive,
}

/// Height and padding scale of a [`Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// A native NSH button powered by `nsh-base` and styled with NSH Monograph tokens.
pub struct Button {
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    leading_icon: Option<Icon>,
    trailing_icon: Option<Icon>,
    tooltip: Option<SharedString>,
    disabled: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Button {
    /// Create a button with a concise verb-phrase label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Ink,
            size: ButtonSize::Md,
            leading_icon: None,
            trailing_icon: None,
            tooltip: None,
            disabled: false,
            on_press: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn leading_icon(mut self, ic: Icon) -> Self {
        self.leading_icon = Some(ic);
        self
    }

    pub fn trailing_icon(mut self, ic: Icon) -> Self {
        self.trailing_icon = Some(ic);
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Button {
    fn into_element(self) -> AnyElement {
        let variant = self.variant;
        let disabled = self.disabled;
        let size = self.size;
        let (height, pad_x, font_size, icon_px) = match size {
            ButtonSize::Sm => (28.0, 10.0, 12.0, 13.0),
            ButtonSize::Md => (34.0, 14.0, 13.0, 15.0),
            ButtonSize::Lg => (40.0, 18.0, 14.0, 17.0),
        };

        let mut root = nsh_base::button()
            .disabled(disabled)
            .accessibility_label(Some(self.label.clone()))
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .h(px(height))
            .px(px(pad_x))
            .rounded(move || {
                let r = theme().radii;
                match size {
                    ButtonSize::Sm => r.xs,
                    ButtonSize::Md => r.sm,
                    ButtonSize::Lg => r.md,
                }
            })
            .border_1()
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
            .transition_colors()
            .duration(move || theme().motion.state_change_ms)
            .ease_bezier(0.2, 0.0, 0.0, 1.0)
            .bg(move || {
                let c = theme().colors;
                match variant {
                    ButtonVariant::Ink => c.ink_action,
                    ButtonVariant::Accent => c.accent,
                    ButtonVariant::Secondary => c.surface_raised,
                    ButtonVariant::Ghost => AdaptiveColor::TRANSPARENT,
                    ButtonVariant::Destructive => c.vermilion,
                }
            })
            .border_color(move || {
                let c = theme().colors;
                match variant {
                    ButtonVariant::Secondary => c.border,
                    ButtonVariant::Ink
                    | ButtonVariant::Accent
                    | ButtonVariant::Ghost
                    | ButtonVariant::Destructive => AdaptiveColor::TRANSPARENT,
                }
            });

        if disabled {
            root = root.opacity(0.42);
        } else {
            match variant {
                ButtonVariant::Ink | ButtonVariant::Accent | ButtonVariant::Destructive => {
                    root = root.shadow(crate::theme::Theme::solid_button_shadows());
                }
                ButtonVariant::Secondary => {
                    root = root.shadow(crate::theme::Theme::card_shadows());
                }
                ButtonVariant::Ghost => {}
            }

            root = root
                .hover(move |s| {
                    let s = s.bg(move || {
                        let c = theme().colors;
                        match variant {
                            ButtonVariant::Ink => c.ink_action_hover,
                            ButtonVariant::Accent => c.accent_hover,
                            ButtonVariant::Secondary | ButtonVariant::Ghost => c.surface_hover,
                            ButtonVariant::Destructive => c.vermilion_hover,
                        }
                    });
                    if matches!(variant, ButtonVariant::Secondary) {
                        s.border_color(move || theme().colors.border_control)
                    } else {
                        s
                    }
                })
                .active(move |s| {
                    s.bg(move || {
                        let c = theme().colors;
                        match variant {
                            ButtonVariant::Ink => c.ink_action,
                            ButtonVariant::Accent => c.accent_pressed,
                            ButtonVariant::Secondary | ButtonVariant::Ghost => c.surface_sunken,
                            ButtonVariant::Destructive => c.vermilion_hover,
                        }
                    })
                })
                .focus_visible(|s| {
                    s.border_color(move || theme().colors.accent_text)
                        .ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                });

            if let Some(cb) = self.on_press {
                root = root.on_press(move |_: &()| cb());
            }
        }

        let fg = move || {
            let c = theme().colors;
            match variant {
                ButtonVariant::Ink => c.on_ink_action,
                ButtonVariant::Accent => c.on_accent,
                ButtonVariant::Secondary | ButtonVariant::Ghost => c.on_surface,
                ButtonVariant::Destructive => c.on_vermilion,
            }
        };

        if let Some(ic) = self.leading_icon {
            root = root.child(icon(ic).size(px(icon_px)).text_color(fg));
        }

        root = root.child(
            text(self.label)
                .text_size(px(font_size))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .text_color(fg),
        );

        if let Some(ic) = self.trailing_icon {
            root = root.child(icon(ic).size(px(icon_px)).text_color(fg));
        }

        if let Some(tip) = self.tooltip {
            root = root.tooltip(crate::overlay::Tooltip::new(tip).hint());
        }

        root.into_element()
    }
}