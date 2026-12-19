//! Compact action surfaces built on headless [`nsh_base::Button`] and
//! [`nsh_base::Toolbar`] (giving automatic WAI-ARIA arrow-key roving focus).

use std::rc::Rc;

use nsh_core::{geometry::Axis, prelude::*};
use nsh_icon::{Icon, icon};

use crate::button::{ButtonSize, ButtonVariant};
use crate::theme::{Theme, theme};

/// Square icon-only button powered by `nsh_base::button()` and [`nsh_icon::Icon`]
/// with proportional corner radii (`Sm 4px / Md 6px / Lg 8px`) and auto-scaled
/// vector icon size (`14 / 16 / 20 px`).
pub struct IconButton {
    icon: Icon,
    accessibility_label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    tooltip: Option<SharedString>,
    disabled: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl IconButton {
    /// Create a square button displaying any [`nsh_icon::Icon`] (e.g. `Lucide::Plus`).
    pub fn new(ic: Icon, label: impl Into<SharedString>) -> Self {
        Self {
            icon: ic,
            accessibility_label: label.into(),
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Md,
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

impl IntoElement for IconButton {
    fn into_element(self) -> AnyElement {
        let variant = self.variant;
        let size = self.size;
        let disabled = self.disabled;
        let (dim, icon_px) = match size {
            ButtonSize::Sm => (28.0, 14.0),
            ButtonSize::Md => (34.0, 16.0),
            ButtonSize::Lg => (40.0, 20.0),
        };

        let mut el = nsh_base::button()
            .disabled(disabled)
            .accessibility_label(Some(self.accessibility_label))
            .w(px(dim))
            .h(px(dim))
            .items_center()
            .justify_center()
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
                if matches!(variant, ButtonVariant::Secondary) {
                    c.border
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            });

        if disabled {
            el = el.opacity(0.42);
        } else {
            if matches!(variant, ButtonVariant::Secondary) {
                el = el.shadow(Theme::card_shadows());
            } else if !matches!(variant, ButtonVariant::Ghost) {
                el = el.shadow(Theme::solid_button_shadows());
            }
            el = el
                .hover(move |s| {
                    s.bg(move || {
                        let c = theme().colors;
                        match variant {
                            ButtonVariant::Ink => c.ink_action_hover,
                            ButtonVariant::Accent => c.accent_hover,
                            ButtonVariant::Secondary | ButtonVariant::Ghost => c.surface_hover,
                            ButtonVariant::Destructive => c.vermilion_hover,
                        }
                    })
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
                el = el.on_press(move |_: &()| cb());
            }
        }

        let fg_color = move || {
            let c = theme().colors;
            match variant {
                ButtonVariant::Ink => c.on_ink_action,
                ButtonVariant::Accent => c.on_accent,
                ButtonVariant::Secondary | ButtonVariant::Ghost => c.on_surface,
                ButtonVariant::Destructive => c.on_vermilion,
            }
        };

        if let Some(tip) = self.tooltip {
            el = el.tooltip(crate::overlay::Tooltip::new(tip).hint());
        }

        el.child(icon(self.icon).size(px(icon_px)).text_color(fg_color))
            .into_element()
    }
}

/// Joined horizontal toolbar group backed by [`nsh_base::ToolbarGroup`]
/// sharing outer `6px` corners and 1px hairlines.
pub struct ToolbarGroup {
    items: Vec<(SharedString, Rc<dyn Fn()>)>,
}

impl Default for ToolbarGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl ToolbarGroup {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn item(mut self, label: impl Into<SharedString>, on_press: impl Fn() + 'static) -> Self {
        self.items.push((label.into(), Rc::new(on_press)));
        self
    }
}

impl IntoElement for ToolbarGroup {
    fn into_element(self) -> AnyElement {
        let len = self.items.len();
        let mut group = nsh_base::toolbar_group()
            .flex_row()
            .items_center()
            .overflow_hidden()
            .rounded(move || theme().radii.sm)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows());

        for (idx, (label, cb)) in self.items.into_iter().enumerate() {
            let mut btn = nsh_base::button()
                .accessibility_label(Some(label.clone()))
                .h(px(32.0))
                .px(px(12.0))
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .hover(|s| s.bg(move || theme().colors.surface_hover))
                .active(|s| s.bg(move || theme().colors.surface_sunken))
                .focus_visible(|s| {
                    s.ring(px(3.0))
                        .ring_color(move || theme().colors.accent_halo)
                })
                .on_press(move |_: &()| cb())
                .child(
                    text(label)
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .whitespace_nowrap()
                        .text_color(move || theme().colors.on_surface),
                );
            if idx + 1 < len {
                btn = btn
                    .border_r_1()
                    .border_color(move || theme().colors.border);
            }
            group = group.child(btn);
        }

        group.into_element()
    }
}

/// Quiet `42px` horizontal toolbar strip powered by [`nsh_base::Toolbar`]
/// (single Tab stop with Left/Right/Home/End roving keyboard navigation).
pub struct Toolbar {
    children: Vec<AnyElement>,
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

impl Toolbar {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_element());
        self
    }

    pub fn separator(mut self) -> Self {
        self.children.push(
            nsh_base::toolbar_separator()
                .w(px(1.0))
                .h(px(18.0))
                .mx(px(4.0))
                .bg(move || theme().colors.border)
                .into_element(),
        );
        self
    }
}

impl IntoElement for Toolbar {
    fn into_element(self) -> AnyElement {
        let mut bar = nsh_base::toolbar()
            .axis(Axis::Horizontal)
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .h(px(42.0))
            .px(px(10.0))
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(Theme::card_shadows());

        for child in self.children {
            bar = bar.child(child);
        }
        bar.into_element()
    }
}