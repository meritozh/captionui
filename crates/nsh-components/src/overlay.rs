//! Floating surfaces backed by `nsh-base`: [`ModalDialog`] (`nsh_base::dialog`),
//! concentric [`PopoverMenu`] (`nsh_base::popover`), [`Toast`] (`nsh_base::toast`),
//! and [`Tooltip`] (with [`Tooltip::hint`] backed by `nsh_base::tooltip`).

use std::rc::Rc;

use nsh_base::{
    PopoverEvent, TooltipElement, button as base_button, dialog, popover, toast,
    tooltip as base_tooltip,
};
use nsh_core::prelude::*;

use crate::badge::{DotTone, StatusDot};
use crate::theme::theme;

fn floating_shadows() -> [BoxShadow; 2] {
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
            offset_y: px(12.0),
            blur: px(32.0),
            spread: px(0.0),
            color: rgba(0x14151822).to_packed(),
            inset: false,
        },
    ]
}

/// Focus-locked modal [`ModalDialog`] (`10px` radius, machined rim, calm scrim)
/// backed by [`nsh_base::dialog`].
///
/// Body and action slots take builder closures so the dialog can be opened,
/// dismissed, and reopened cleanly any number of times.
pub struct ModalDialog {
    open: Signal<bool>,
    eyebrow: Option<SharedString>,
    title: SharedString,
    description: Option<SharedString>,
    body: Vec<Rc<dyn Fn() -> AnyElement>>,
    actions: Vec<Rc<dyn Fn() -> AnyElement>>,
}

impl ModalDialog {
    pub fn new(open: Signal<bool>, title: impl Into<SharedString>) -> Self {
        Self {
            open,
            eyebrow: None,
            title: title.into(),
            description: None,
            body: Vec::new(),
            actions: Vec::new(),
        }
    }

    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn child<E: IntoElement>(mut self, builder: impl Fn() -> E + 'static) -> Self {
        self.body.push(Rc::new(move || builder().into_element()));
        self
    }

    pub fn action<E: IntoElement>(mut self, builder: impl Fn() -> E + 'static) -> Self {
        self.actions.push(Rc::new(move || builder().into_element()));
        self
    }
}

impl IntoElement for ModalDialog {
    fn into_element(self) -> AnyElement {
        let open = self.open;
        let eyebrow = self.eyebrow;
        let title = self.title;
        let description = self.description;
        let body = Rc::new(self.body);
        let actions = Rc::new(self.actions);

        let initially_open = open.get_untracked();
        let mounted = signal(initially_open);
        let generation = signal(0u64);
        let progress = animated_value(if initially_open { 1.0 } else { 0.0 });

        // Drive stationary backdrop fade + subtle panel settle/exit before unmount.
        effect(move || {
            let is_open = open.get();
            let next_gen = generation.get_untracked().wrapping_add(1);
            generation.set(next_gen);

            if is_open {
                mounted.set(true);
                if reduce_motion() {
                    progress.set(1.0);
                } else {
                    let enter_ms = theme().motion.surface_enter_ms;
                    spawn(async move {
                        next_frame().await;
                        if generation.get_untracked() != next_gen {
                            return;
                        }
                        let _ = progress
                            .timing(1.0, enter_ms, Easing::Bezier(0.16, 1.0, 0.3, 1.0))
                            .await;
                    });
                }
            } else if mounted.get_untracked() {
                if reduce_motion() {
                    progress.set(0.0);
                    mounted.set(false);
                } else {
                    let exit_ms = theme().motion.surface_exit_ms;
                    spawn(async move {
                        let _ = progress
                            .timing(0.0, exit_ms, Easing::Bezier(0.3, 0.0, 1.0, 1.0))
                            .await;
                        if generation.get_untracked() == next_gen && !open.get_untracked() {
                            mounted.set(false);
                        }
                    });
                }
            }
        });

        let panel_scale = progress.mul(0.035).add(0.965);
        let panel_lift = progress.mul(-6.0).add(6.0);

        when(
            move || mounted.get(),
            move || {
                let title_a11y = title.clone();
                let mut panel = view()
                    .flex_col()
                    .w(px(420.0))
                    .p(px(24.0))
                    .gap(px(16.0))
                    .rounded(move || theme().radii.lg)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(floating_shadows())
                    .bind_opacity(&progress)
                    .bind_scale(&panel_scale)
                    .bind_translate_y(&panel_lift);

                let mut head = view().flex_col().gap(px(4.0));
                if let Some(ref e) = eyebrow {
                    head = head.child(
                        text(e.clone())
                            .text_size(px(10.0))
                            .font_family(move || theme().typography.font_mono)
                            .letter_spacing(px(1.1))
                            .text_color(move || theme().colors.on_surface_muted),
                    );
                }
                head = head.child(
                    text(title.clone())
                        .text_size(px(18.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().colors.on_surface),
                );
                panel = panel.child(head);

                if let Some(ref desc) = description {
                    panel = panel.child(
                        text(desc.clone())
                            .text_size(px(13.0))
                            .text_color(move || theme().colors.on_surface_secondary),
                    );
                }

                for build_item in body.iter() {
                    panel = panel.child(build_item());
                }

                if !actions.is_empty() {
                    let mut footer = view()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .pt(px(6.0));
                    for build_btn in actions.iter() {
                        footer = footer.child(build_btn());
                    }
                    panel = panel.child(footer);
                }

                // Stationary full-viewport scrim (fade only, never slides or scales).
                let backdrop = view()
                    .absolute()
                    .inset_0()
                    .bg(AdaptiveColor::new(rgba(0x1415183D), rgba(0x000000A6)))
                    .bind_opacity(&progress)
                    .on_press(move || open.set(false));

                let stage = view()
                    .relative()
                    .w_full()
                    .h_full()
                    .items_center()
                    .justify_center()
                    .child(backdrop)
                    .child(panel.on_press(|| {}));

                dialog()
                    .label(title_a11y)
                    .animation(ModalAnimation::None)
                    .close_on_escape(false)
                    .on_cancel(move || open.set(false))
                    .child(stage)
                    .into_element()
            },
        )
        .into_element()
    }
}

/// One action or separator inside a [`PopoverMenu`] or [`crate::context_menu::ContextMenu`].
pub enum MenuItem {
    Action {
        label: SharedString,
        shortcut: Option<SharedString>,
        destructive: bool,
        on_select: Rc<dyn Fn()>,
    },
    Separator,
}

impl MenuItem {
    pub fn action(label: impl Into<SharedString>, on_select: impl Fn() + 'static) -> Self {
        Self::Action {
            label: label.into(),
            shortcut: None,
            destructive: false,
            on_select: Rc::new(on_select),
        }
    }

    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        if let Self::Action { shortcut, .. } = &mut self {
            *shortcut = Some(key.into());
        }
        self
    }

    pub fn destructive(mut self) -> Self {
        if let Self::Action { destructive, .. } = &mut self {
            *destructive = true;
        }
        self
    }
}

/// Concentric floating dropdown menu (`6px` items + `4px` padding = `10px` tray)
/// backed by [`nsh_base::Popover`] anchored to an [`ElementRef`].
pub struct PopoverMenu {
    open: Signal<bool>,
    anchor: ElementRef,
    items: Vec<MenuItem>,
}

impl PopoverMenu {
    pub fn new(open: Signal<bool>, anchor: ElementRef, items: Vec<MenuItem>) -> Self {
        Self {
            open,
            anchor,
            items,
        }
    }
}

impl IntoElement for PopoverMenu {
    fn into_element(self) -> AnyElement {
        let open = self.open;
        let anchor = self.anchor;

        let mut tray = view()
            .role(AccessibilityRole::Menu)
            .flex_col()
            .w_full()
            .gap(px(2.0));

        for item in self.items {
            match item {
                MenuItem::Separator => {
                    tray = tray.child(
                        view()
                            .h(px(1.0))
                            .mx(px(6.0))
                            .my(px(4.0))
                            .bg(move || theme().colors.border_subtle),
                    );
                }
                MenuItem::Action {
                    label,
                    shortcut,
                    destructive,
                    on_select,
                } => {
                    let mut row = base_button()
                        .role(Some(AccessibilityRole::Menuitem))
                        .accessibility_label(Some(label.clone()))
                        .on_press(move || {
                            open.set(false);
                            on_select();
                        })
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .h(px(32.0))
                        .px(px(10.0))
                        .rounded(move || theme().radii.sm)
                        .cursor(Cursor::Pointer)
                        .hover(|s| s.bg(move || theme().colors.surface_sunken))
                        .focus_visible(|s| {
                            s.bg(move || theme().colors.surface_sunken)
                                .ring(px(2.0))
                                .ring_color(move || theme().colors.accent_halo)
                        })
                        .child(
                            text(label)
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || {
                                    let c = theme().colors;
                                    if destructive {
                                        c.vermilion
                                    } else {
                                        c.on_surface
                                    }
                                }),
                        );

                    if let Some(sc) = shortcut {
                        row = row.child(
                            text(sc)
                                .text_size(px(11.0))
                                .font_family(move || theme().typography.font_mono)
                                .text_color(move || theme().colors.on_surface_muted),
                        );
                    }
                    tray = tray.child(row);
                }
            }
        }

        popover()
            .open(move || Some(open.get()))
            .on_open_change(move |ev: &PopoverEvent| {
                if let PopoverEvent::OpenChange(next, _) = *ev {
                    open.set(next);
                }
            })
            .anchor(anchor)
            .offset(px(6.0))
            .popup_style(|s| {
                s.flex_col()
                    .w(px(248.0))
                    .p(px(4.0))
                    .rounded(move || theme().radii.lg)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(floating_shadows())
                    .opacity(1.0)
                    .scale(1.0)
                    .translate_y(px(0.0))
                    .transition_all()
                    .duration(move || theme().motion.popover_enter_ms)
            })
            .popup_starting_style(|s| s.opacity(0.0).scale(0.97).translate_y(px(-4.0)))
            .popup_ending_style(|s| {
                s.opacity(0.0)
                    .scale(0.97)
                    .translate_y(px(-4.0))
                    .duration(move || theme().motion.state_change_ms)
            })
            .child(tray)
            .into_element()
    }
}

/// Quiet `10px` notification notice backed by [`nsh_base::Toast`] (`role="alert"`,
/// screen-reader live announcement, and optional swipe-to-dismiss) with a
/// single-point [`StatusDot`].
pub struct Toast {
    tone: DotTone,
    title: SharedString,
    subtitle: Option<SharedString>,
    meta: Option<SharedString>,
    on_dismiss: Option<Rc<dyn Fn()>>,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            tone: DotTone::Success,
            title: title.into(),
            subtitle: None,
            meta: None,
            on_dismiss: None,
        }
    }

    pub fn tone(mut self, tone: DotTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Toast {
    fn into_element(self) -> AnyElement {
        let a11y = match &self.subtitle {
            Some(sub) => SharedString::from(format!("{}: {}", self.title, sub)),
            None => self.title.clone(),
        };

        let mut text_col = view().flex_col().gap(px(2.0)).child(
            text(self.title)
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().colors.on_surface),
        );

        if let Some(sub) = self.subtitle {
            text_col = text_col.child(
                text(sub)
                    .text_size(px(12.0))
                    .text_color(move || theme().colors.on_surface_secondary),
            );
        }

        let swipe = self.on_dismiss.as_ref().map(|_| nsh_base::SwipeDirection::Right);

        let mut root = toast()
            .accessibility_label(Some(a11y))
            .swipe_direction(swipe)
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(14.0))
            .px(px(16.0))
            .py(px(13.0))
            .rounded(move || theme().radii.lg)
            .bg(move || theme().colors.surface_raised)
            .border_1()
            .border_color(move || theme().colors.border)
            .shadow(crate::theme::Theme::card_shadows())
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(StatusDot::new(self.tone).size(6.0))
                    .child(text_col),
            );

        if let Some(cb) = self.on_dismiss {
            root = root.on_dismiss_request(move || cb());
        }

        if let Some(meta) = self.meta {
            root = root.child(
                text(meta)
                    .text_size(px(10.0))
                    .font_family(move || theme().typography.font_mono)
                    .letter_spacing(px(1.0))
                    .tabular_nums()
                    .text_color(move || theme().colors.on_surface_muted),
            );
        }

        root.into_element()
    }
}

/// Inverted high-contrast tooltip capsule (`6px` radius).
///
/// Can be mounted inline as a specimen element (`IntoElement`) or attached to any
/// interactive control via `.tooltip(Tooltip::new("...").hint())` using [`nsh_base::Tooltip`].
pub struct Tooltip {
    label: SharedString,
}

impl Tooltip {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
        }
    }

    /// Converts this tooltip into an anchored [`nsh_base::TooltipElement`] hint
    /// suitable for `.tooltip(...)` on any element or component.
    pub fn hint(self) -> TooltipElement {
        base_tooltip()
            .offset(px(6.0))
            .px(px(10.0))
            .py(px(6.0))
            .rounded(move || theme().radii.sm)
            .bg(move || theme().colors.tooltip_bg)
            .shadow(floating_shadows())
            .opacity(1.0)
            .scale(1.0)
            .transition_all()
            .duration(move || theme().motion.state_change_ms)
            .starting_style(|s| s.opacity(0.0).scale(0.97))
            .ending_style(|s| s.opacity(0.0).scale(0.97))
            .child(
                text(self.label)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .text_color(move || theme().colors.tooltip_fg),
            )
    }
}

impl nsh_core::element::IntoTooltip for Tooltip {
    fn apply_tooltip(self, node: &mut nsh_core::element::ElNode) {
        self.hint().apply_tooltip(node);
    }
}

impl IntoElement for Tooltip {
    fn into_element(self) -> AnyElement {
        view()
            .px(px(10.0))
            .py(px(6.0))
            .rounded(move || theme().radii.sm)
            .bg(move || theme().colors.tooltip_bg)
            .shadow(floating_shadows())
            .child(
                text(self.label)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .text_color(move || theme().colors.tooltip_fg),
            )
            .into_element()
    }
}