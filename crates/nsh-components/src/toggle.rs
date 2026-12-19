//! Pressable [`Toggle`] and roving-focus [`ToggleGroup`] controls backed by
//! [`nsh_base::Toggle`] and [`nsh_base::ToggleGroup`], styled with Monograph
//! monochrome ink active fills, proportional radii, and soft focus halos.

use nsh_core::{geometry::Axis, prelude::*};
use nsh_icon::{Icon, icon};

use crate::badge::{DotTone, StatusDot};
use crate::theme::{Theme, theme};

/// Compact height scale of a [`Toggle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleSize {
    Sm,
    #[default]
    Md,
}

/// Visual surface of an unpressed [`Toggle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleVariant {
    /// Raised hairline control matching secondary buttons.
    #[default]
    Outline,
    /// Borderless quiet control suited for dense toolbars.
    Ghost,
}

/// Two-state pressable control backed by [`nsh_base::Toggle`].
pub struct Toggle {
    label: Option<SharedString>,
    icon: Option<Icon>,
    dot: Option<DotTone>,
    accessibility_label: Option<SharedString>,
    pressed: Signal<bool>,
    size: ToggleSize,
    variant: ToggleVariant,
    disabled: bool,
}

impl Toggle {
    pub fn new(label: impl Into<SharedString>, pressed: Signal<bool>) -> Self {
        Self {
            label: Some(label.into()),
            icon: None,
            dot: None,
            accessibility_label: None,
            pressed,
            size: ToggleSize::Md,
            variant: ToggleVariant::Outline,
            disabled: false,
        }
    }

    /// Icon-only toggle with an accessible label.
    pub fn icon(ic: Icon, label: impl Into<SharedString>, pressed: Signal<bool>) -> Self {
        Self {
            label: None,
            icon: Some(ic),
            dot: None,
            accessibility_label: Some(label.into()),
            pressed,
            size: ToggleSize::Md,
            variant: ToggleVariant::Outline,
            disabled: false,
        }
    }

    pub fn leading_icon(mut self, ic: Icon) -> Self {
        self.icon = Some(ic);
        self
    }

    pub fn dot(mut self, tone: DotTone) -> Self {
        self.dot = Some(tone);
        self
    }

    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl IntoElement for Toggle {
    fn into_element(self) -> AnyElement {
        let pressed = self.pressed;
        let disabled = self.disabled;
        let variant = self.variant;
        let size = self.size;
        let (height, pad_x, font_size, icon_px) = match size {
            ToggleSize::Sm => (28.0, 9.0, 12.0, 13.0),
            ToggleSize::Md => (32.0, 11.0, 12.5, 14.0),
        };
        let a11y = self.accessibility_label.or_else(|| self.label.clone());

        let fg = move || {
            let c = theme().colors;
            if pressed.get() {
                c.on_ink_action
            } else {
                c.on_surface
            }
        };

        let mut el = nsh_base::toggle()
            .pressed(move || pressed.get())
            .disabled(disabled)
            .accessibility_label(a11y)
            .on_change(move |next: &bool| pressed.set(*next))
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .h(px(height))
            .px(px(if self.label.is_none() { 0.0 } else { pad_x }))
            .when(self.label.is_none(), |v| v.w(px(height)))
            .rounded(move || {
                let r = theme().radii;
                match size {
                    ToggleSize::Sm => r.xs,
                    ToggleSize::Md => r.sm,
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
            .bg(move || {
                let c = theme().colors;
                if pressed.get() {
                    c.ink_action
                } else {
                    match variant {
                        ToggleVariant::Outline => c.surface_raised,
                        ToggleVariant::Ghost => AdaptiveColor::TRANSPARENT,
                    }
                }
            })
            .border_color(move || {
                let c = theme().colors;
                if pressed.get() {
                    c.ink_action
                } else {
                    match variant {
                        ToggleVariant::Outline => c.border,
                        ToggleVariant::Ghost => AdaptiveColor::TRANSPARENT,
                    }
                }
            });

        if disabled {
            el = el.opacity(0.42);
        } else {
            el = el
                .hover(move |s| {
                    s.bg(move || {
                        let c = theme().colors;
                        if pressed.get() {
                            c.ink_action_hover
                        } else {
                            c.surface_hover
                        }
                    })
                })
                .focus_visible(|s| {
                    s.border_color(move || theme().colors.accent_text)
                        .ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                });
        }

        if let Some(tone) = self.dot {
            el = el.child(StatusDot::new(tone).size(5.0));
        }
        if let Some(ic) = self.icon {
            el = el.child(icon(ic).size(px(icon_px)).text_color(fg));
        }
        if let Some(label) = self.label {
            el = el.child(
                text(label)
                    .text_size(px(font_size))
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .text_color(fg),
            );
        }

        el.into_element()
    }
}

/// Roving-focus container for [`Toggle`] buttons backed by [`nsh_base::ToggleGroup`].
pub struct ToggleGroup {
    axis: Axis,
    disabled: bool,
    children: Vec<AnyElement>,
}

impl Default for ToggleGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl ToggleGroup {
    pub fn new() -> Self {
        Self {
            axis: Axis::Horizontal,
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn child(mut self, item: impl IntoElement) -> Self {
        self.children.push(item.into_element());
        self
    }
}

impl IntoElement for ToggleGroup {
    fn into_element(self) -> AnyElement {
        let mut group = nsh_base::toggle_group()
            .axis(Some(self.axis))
            .disabled(self.disabled)
            .map(|v| match self.axis {
                Axis::Horizontal => v.flex_row().items_center(),
                Axis::Vertical => v.flex_col().items_stretch(),
            })
            .gap(px(4.0))
            .p(px(3.0))
            .rounded(move || theme().radii.md)
            .bg(move || theme().colors.surface_sunken)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows());

        for child in self.children {
            group = group.child(child);
        }

        group.into_element()
    }
}