//! Instant-filter [`CommandPalette`] backed by [`nsh_base::dialog`] and
//! [`nsh_base::Command`] (`520px` floating surface, stationary fading scrim,
//! keyboard roving highlight, grouped monochrome rows, and crisp
//! [`crate::feedback::Kbd`] shortcut hints).

use std::{rc::Rc, time::Duration};

use nsh_base::{CommandEntry, CommandGroup, CommandItem as BaseCommandItem, command, dialog};
use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::feedback::Kbd;
use crate::theme::{Theme, theme};

/// One searchable command entry in a [`CommandPalette`].
#[derive(Clone)]
pub struct CommandItem {
    pub group: SharedString,
    pub label: SharedString,
    pub keywords: SharedString,
    pub shortcut: Option<SharedString>,
    pub on_select: Rc<dyn Fn()>,
}

impl CommandItem {
    pub fn new(
        group: impl Into<SharedString>,
        label: impl Into<SharedString>,
        on_select: impl Fn() + 'static,
    ) -> Self {
        Self {
            group: group.into(),
            label: label.into(),
            keywords: SharedString::new_static(""),
            shortcut: None,
            on_select: Rc::new(on_select),
        }
    }

    pub fn keywords(mut self, keywords: impl Into<SharedString>) -> Self {
        self.keywords = keywords.into();
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }
}

fn palette_shadows() -> [BoxShadow; 2] {
    Theme::dialog_shadows()
}

/// Filterable command palette overlay following NSH Monograph.
pub struct CommandPalette {
    open: Signal<bool>,
    placeholder: SharedString,
    items: Vec<CommandItem>,
}

impl CommandPalette {
    pub fn new(open: Signal<bool>, items: Vec<CommandItem>) -> Self {
        Self {
            open,
            placeholder: SharedString::new_static("输入命令或搜索组件..."),
            items,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl IntoElement for CommandPalette {
    fn into_element(self) -> AnyElement {
        let open = self.open;
        let placeholder = self.placeholder;
        let items = Rc::new(self.items);

        const SCRIM_IN_MS: f32 = 220.0;
        const SCRIM_OUT_MS: f32 = 160.0;

        let initially_open = open.get_untracked();
        let mounted = signal(initially_open);
        let entering = stored(false);
        let generation = stored(0u64);
        let scrim_opacity = animated_value(if initially_open { 1.0 } else { 0.0 });
        let panel_progress = animated_value(if initially_open { 1.0 } else { 0.0 });

        let start_enter = move || {
            let enter_ms = untracked(|| theme().motion.popover_enter_ms);
            if reduce_motion() {
                scrim_opacity.set(1.0);
                panel_progress.set(1.0);
            } else {
                let _ = scrim_opacity.timing(1.0, SCRIM_IN_MS, Easing::EaseOut);
                let _ = panel_progress.timing(1.0, enter_ms, Easing::Bezier(0.16, 1.0, 0.3, 1.0));
            }
        };

        effect(move || {
            let is_open = open.get();
            untracked(|| {
                let next_gen = generation.get().wrapping_add(1);
                generation.replace(next_gen);

                if is_open {
                    if mounted.get_untracked() {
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
                        let exit_ms = theme().motion.state_change_ms;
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

        let panel_scale = panel_progress.mul(0.025).add(0.975);
        let panel_lift = panel_progress.mul(-6.0).add(6.0);

        when(
            move || mounted.get(),
            move || {
                let highlighted = signal(None::<SharedString>);
                let base_items: Vec<BaseCommandItem> = items
                    .iter()
                    .enumerate()
                    .map(|(idx, item)| {
                        let mut kw = vec![item.group.clone()];
                        if !item.keywords.is_empty() {
                            kw.push(item.keywords.clone());
                        }
                        BaseCommandItem::new(idx.to_string(), item.label.clone())
                            .group(item.group.clone())
                            .keywords(kw)
                    })
                    .collect();

                let items_for_render = items.clone();
                let items_for_select = items.clone();

                let cmd = command()
                    .items(base_items)
                    .placeholder(Some(placeholder.clone()))
                    .auto_focus(true)
                    .separator(false)
                    .accessibility_label(Some(SharedString::new_static("Command palette")))
                    .search_prefix(
                        icon(Lucide::Search)
                            .size(px(15.0))
                            .text_color(move || theme().colors.on_surface_muted),
                    )
                    .search_suffix(Kbd::new("ESC"))
                    .search_bar_style(|s| {
                        s.flex_row()
                            .items_center()
                            .h(px(46.0))
                            .px(px(16.0))
                            .gap(px(10.0))
                            .border_b_1()
                            .border_color(move || theme().colors.border)
                    })
                    .search_style(|s| {
                        s.flex_1()
                            .h_full()
                            .text_size(px(14.0))
                            .text_color(move || theme().colors.on_surface)
                            .placeholder_color(move || theme().colors.on_surface_muted)
                            .caret_color(move || theme().colors.accent_text)
                    })
                    .list_style(|s| s.max_h(px(320.0)).p(px(6.0)).gap(px(2.0)))
                    .empty(
                        view()
                            .py(px(32.0))
                            .items_center()
                            .justify_center()
                            .child(
                                text("没有匹配的命令")
                                    .text_size(px(13.0))
                                    .text_color(move || theme().colors.on_surface_muted),
                            ),
                    )
                    .render_group(|g: &CommandGroup| {
                        view().px(px(10.0)).pt(px(8.0)).pb(px(4.0)).child(
                            text(g.heading.clone())
                                .text_size(px(10.0))
                                .font_family(move || theme().typography.font_mono)
                                .letter_spacing(px(1.1))
                                .text_color(move || theme().colors.on_surface_muted),
                        )
                    })
                    .item_style(|s| s.w_full().rounded(move || theme().radii.sm))
                    .on_highlight_change(move |hl: &Option<SharedString>| {
                        highlighted.set(hl.clone());
                    })
                    .on_select(move |id: &SharedString| {
                        open.set(false);
                        if let Ok(idx) = id.parse::<usize>()
                            && let Some(item) = items_for_select.get(idx)
                        {
                            (item.on_select)();
                        }
                    })
                    .on_cancel(move || open.set(false))
                    .render_item(move |entry: &CommandEntry| {
                        let id = entry.id.clone();
                        let shortcut = entry
                            .id
                            .parse::<usize>()
                            .ok()
                            .and_then(|idx| items_for_render.get(idx))
                            .and_then(|item| item.shortcut.clone());

                        let mut row = view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .w_full()
                            .h(px(36.0))
                            .px(px(10.0))
                            .rounded(move || theme().radii.sm)
                            .cursor(Cursor::Pointer)
                            .bg(move || {
                                if highlighted.with(|h| h.as_ref() == Some(&id)) {
                                    theme().colors.surface_sunken
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .hover(|s| s.bg(move || theme().colors.surface_sunken))
                            .child(
                                text(entry.label.clone())
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(move || theme().colors.on_surface),
                            );

                        if let Some(sc) = shortcut {
                            row = row.child(Kbd::new(sc));
                        }
                        row
                    })
                    .w_full();

                let panel = view()
                    .flex_col()
                    .w(px(520.0))
                    .overflow_hidden()
                    .rounded(move || theme().radii.lg)
                    .bg(move || theme().colors.surface_raised)
                    .border_1()
                    .border_color(move || theme().colors.border)
                    .shadow(palette_shadows())
                    .bind_opacity(&panel_progress)
                    .bind_scale(&panel_scale)
                    .bind_translate_y(&panel_lift)
                    .on_press(|| {})
                    .child(cmd);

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
                    .flex_col()
                    .items_center()
                    .pt(px(108.0))
                    .on_layout(move |_: &Bounds<Points>| {
                        if entering.replace(false) {
                            start_enter();
                        }
                    })
                    .child(backdrop)
                    .child(panel);

                dialog()
                    .label("Command palette")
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