//! Floating surfaces backed by `nsh-base`: [`ModalDialog`] (`nsh_base::dialog`),
//! [`Popover`] (`nsh_base::popover`), [`Toast`] (`nsh_base::toast`),
//! [`ToastStack`] (`nsh_base::toast_stack`), and [`Tooltip`] (with
//! [`Tooltip::hint`] backed by `nsh_base::tooltip`).

use std::{rc::Rc, time::Duration};

pub use nsh_base::{Anchor, ToastManager, ToastMotion, ToastOptions};
use nsh_base::{
    PopoverEvent, TooltipElement, dialog, popover, toast, toast_stack, tooltip as base_tooltip,
};
use nsh_core::prelude::*;

use crate::badge::{DotTone, StatusDot};
use crate::theme::{Theme, theme};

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

        const SCRIM_IN_MS: f32 = 240.0;
        const SCRIM_OUT_MS: f32 = 180.0;

        let initially_open = open.get_untracked();
        let mounted = signal(initially_open);
        let entering = stored(false);
        let generation = stored(0u64);
        let scrim_opacity = animated_value(if initially_open { 1.0 } else { 0.0 });
        let panel_progress = animated_value(if initially_open { 1.0 } else { 0.0 });

        let start_enter = move || {
            let enter_ms = untracked(|| theme().motion.surface_enter_ms);
            if reduce_motion() {
                scrim_opacity.set(1.0);
                panel_progress.set(1.0);
            } else {
                let _ = scrim_opacity.timing(1.0, SCRIM_IN_MS, Easing::EaseOut);
                let _ = panel_progress.timing(1.0, enter_ms, Easing::Bezier(0.16, 1.0, 0.3, 1.0));
            }
        };

        // Drive smooth stationary scrim fade (EaseOut/EaseIn) and crisp panel settle/exit.
        effect(move || {
            let is_open = open.get();
            untracked(|| {
                let next_gen = generation.get().wrapping_add(1);
                generation.replace(next_gen);

                if is_open {
                    if mounted.get_untracked() {
                        // Reopened while exiting: retarget smoothly from current mid-flight value.
                        entering.replace(false);
                        start_enter();
                    } else {
                        scrim_opacity.set(0.0);
                        panel_progress.set(0.0);
                        entering.replace(true);
                        mounted.set(true);
                        if reduce_motion() {
                            entering.replace(false);
                            scrim_opacity.set(1.0);
                            panel_progress.set(1.0);
                        } else {
                            // Fallback in case layout already settled without emitting on_layout.
                            set_timeout(Duration::from_millis(24), move || {
                                if generation.get() == next_gen && entering.replace(false) {
                                    start_enter();
                                }
                            });
                        }
                    }
                } else if mounted.get_untracked() {
                    entering.replace(false);
                    if reduce_motion() {
                        scrim_opacity.set(0.0);
                        panel_progress.set(0.0);
                        mounted.set(false);
                    } else {
                        let exit_ms = theme().motion.surface_exit_ms;
                        let scrim_end = scrim_opacity.timing(0.0, SCRIM_OUT_MS, Easing::EaseIn);
                        let _ = panel_progress.timing(
                            0.0,
                            exit_ms,
                            Easing::Bezier(0.3, 0.0, 1.0, 1.0),
                        );
                        let finish = move || {
                            if generation.get() == next_gen && !open.get_untracked() {
                                mounted.set(false);
                            }
                        };
                        spawn(async move {
                            scrim_end.await;
                            finish();
                        });
                        set_timeout(Duration::from_millis(500), finish);
                    }
                }
            });
        });

        let panel_scale = panel_progress.mul(0.035).add(0.965);
        let panel_lift = panel_progress.mul(-6.0).add(6.0);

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
                    .shadow(Theme::dialog_shadows())
                    .bind_opacity(&panel_progress)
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

                // Stationary full-viewport scrim (smooth EaseOut/EaseIn fade only).
                let backdrop = view()
                    .absolute()
                    .inset_0()
                    .focusable(false)
                    .accessibility_elements_hidden(true)
                    .bg(Theme::scrim())
                    .bind_opacity(&scrim_opacity)
                    .on_press(move || {
                        if open.get_untracked() {
                            open.set(false);
                        }
                    });

                let stage = view()
                    .relative()
                    .w_full()
                    .h_full()
                    .items_center()
                    .justify_center()
                    .on_layout(move |_: &Bounds<Points>| {
                        if entering.replace(false) {
                            start_enter();
                        }
                    })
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

/// Anchored floating surface (`10px` radius, machined rim) backed by
/// [`nsh_base::Popover`]. For dropdown action menus, use [`crate::menu::Menu`].
pub struct Popover {
    open: Option<Signal<bool>>,
    trigger: Option<AnyElement>,
    anchor: Option<ElementRef>,
    placement: Placement,
    align: Align,
    width: Option<f32>,
    content: Rc<dyn Fn() -> AnyElement>,
}

impl Popover {
    pub fn new<E: IntoElement>(
        trigger: impl IntoElement,
        content: impl Fn() -> E + 'static,
    ) -> Self {
        Self {
            open: None,
            trigger: Some(trigger.into_element()),
            anchor: None,
            placement: Placement::Bottom,
            align: Align::Start,
            width: None,
            content: Rc::new(move || content().into_element()),
        }
    }

    pub fn anchored<E: IntoElement>(
        open: Signal<bool>,
        anchor: ElementRef,
        content: impl Fn() -> E + 'static,
    ) -> Self {
        Self {
            open: Some(open),
            trigger: None,
            anchor: Some(anchor),
            placement: Placement::Bottom,
            align: Align::Start,
            width: None,
            content: Rc::new(move || content().into_element()),
        }
    }

    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.open = Some(open);
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl IntoElement for Popover {
    fn into_element(self) -> AnyElement {
        let width = self.width;
        let content = (self.content)();

        let mut el = popover()
            .placement(self.placement)
            .align(self.align)
            .offset(px(6.0))
            .popup_style(move |s| {
                let s = s
                    .flex_col()
                    .p(px(14.0))
                    .rounded(move || theme().radii.lg)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(Theme::floating_shadows())
                    .opacity(1.0)
                    .scale(1.0)
                    .translate_y(px(0.0))
                    .transition_all()
                    .duration(move || theme().motion.popover_enter_ms);
                if let Some(w) = width {
                    s.w(px(w))
                } else {
                    s
                }
            })
            .popup_starting_style(|s| s.opacity(0.0).scale(0.97).translate_y(px(-4.0)))
            .popup_ending_style(|s| {
                s.opacity(0.0)
                    .scale(0.97)
                    .translate_y(px(-4.0))
                    .duration(move || theme().motion.state_change_ms)
            })
            .child(content);

        if let Some(open) = self.open {
            el = el
                .open(move || Some(open.get()))
                .on_open_change(move |ev: &PopoverEvent| {
                    if let PopoverEvent::OpenChange(next, _) = *ev {
                        open.set(next);
                    }
                });
        }
        if let Some(trigger) = self.trigger {
            el = el.trigger(trigger);
        }
        if let Some(anchor) = self.anchor {
            el = el.anchor(anchor);
        }

        el.into_element()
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
            .shadow(Theme::card_shadows())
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

/// Stacked toast host backed by [`nsh_base::ToastStack`] (hover-to-expand,
/// Escape-to-dismiss-newest, and viewport edge anchoring).
pub struct ToastStack {
    placement: Anchor,
    width: f32,
    items: Vec<Toast>,
    on_cancel: Option<Rc<dyn Fn()>>,
}

impl Default for ToastStack {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastStack {
    pub fn new() -> Self {
        Self {
            placement: Anchor::BottomRight,
            width: 340.0,
            items: Vec::new(),
            on_cancel: None,
        }
    }

    pub fn placement(mut self, placement: Anchor) -> Self {
        self.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(220.0);
        self
    }

    pub fn toast(mut self, item: Toast) -> Self {
        self.items.push(item);
        self
    }

    pub fn on_cancel(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for ToastStack {
    fn into_element(self) -> AnyElement {
        let mut stack = toast_stack()
            .placement(self.placement)
            .w(px(self.width));

        if let Some(cb) = self.on_cancel {
            stack = stack.on_cancel(move |_: &()| cb());
        }
        for item in self.items {
            stack = stack.child(item);
        }

        stack.into_element()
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
            .shadow(Theme::floating_shadows())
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
            .shadow(Theme::floating_shadows())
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