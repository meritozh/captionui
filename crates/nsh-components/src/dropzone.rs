//! Quiet dashed-hairline [`FileDropZone`] reacting to native OS file drags
//! (`on_file_drag_enter` / `on_file_drag_leave` / `on_file_drop`).

use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::theme;

fn display_filename(uri: &str) -> String {
    let trimmed = uri.strip_prefix("file://").unwrap_or(uri);
    trimmed
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(trimmed)
        .to_owned()
}

const DEFAULT_MAX_VISIBLE: usize = 5;

/// Native file drag-and-drop surface with 1px dashed hairline & focus halo.
pub struct FileDropZone {
    title: SharedString,
    subtitle: SharedString,
    max_visible: usize,
    dropped_files: Signal<Vec<String>>,
    on_drop: Option<Rc<dyn Fn(Vec<String>)>>,
    on_browse: Option<Rc<dyn Fn()>>,
}

impl FileDropZone {
    pub fn new(dropped_files: Signal<Vec<String>>) -> Self {
        Self {
            title: SharedString::new_static("拖放文件到此处，或点击选择"),
            subtitle: SharedString::new_static("支持 JSON、CSV、SVG 与 PNG 文件"),
            max_visible: DEFAULT_MAX_VISIBLE,
            dropped_files,
            on_drop: None,
            on_browse: None,
        }
    }

    /// Maximum number of file rows shown before collapsing the rest (default 5).
    pub fn max_visible(mut self, count: usize) -> Self {
        self.max_visible = count.max(1);
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn on_drop(mut self, handler: impl Fn(Vec<String>) + 'static) -> Self {
        self.on_drop = Some(Rc::new(handler));
        self
    }

    pub fn on_browse(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_browse = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for FileDropZone {
    fn into_element(self) -> AnyElement {
        let dragging = signal(false);
        let dropped = self.dropped_files;
        let max_visible = self.max_visible;
        let on_drop = self.on_drop;
        let on_browse = self.on_browse;

        let mut zone = view()
            .flex_col()
            .items_center()
            .justify_center()
            .w_full()
            .min_h(px(136.0))
            .p(px(24.0))
            .gap(px(8.0))
            .rounded(move || theme().radii.lg)
            .border_1()
            .border_dashed()
            .cursor(Cursor::Pointer)
            .transition_colors()
            .duration(move || theme().motion.state_change_ms)
            .bg(move || {
                let c = theme().colors;
                if dragging.get() {
                    c.surface_hover
                } else {
                    c.surface_raised
                }
            })
            .border_color(move || {
                let c = theme().colors;
                if dragging.get() {
                    c.accent_text
                } else {
                    c.border_control
                }
            })
            .on_file_drag_enter(move |_: &FileDragEvent| dragging.set(true))
            .on_file_drag_leave(move |_: &()| dragging.set(false))
            .on_file_drop(move |e: &FileDropEvent| {
                dragging.set(false);
                let uris = e.uris.clone();
                dropped.set(uris.clone());
                if let Some(cb) = &on_drop {
                    cb(uris);
                }
            })
            .child(
                icon(Lucide::Upload)
                    .size(px(18.0))
                    .text_color(move || {
                        let c = theme().colors;
                        if dragging.get() {
                            c.accent_text
                        } else {
                            c.on_surface_muted
                        }
                    }),
            )
            .child(
                text(move || {
                    if dragging.get() {
                        SharedString::new_static("松开即可导入文件")
                    } else {
                        self.title.clone()
                    }
                })
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    let c = theme().colors;
                    if dragging.get() {
                        c.accent_text
                    } else {
                        c.on_surface
                    }
                }),
            )
            .child(
                text(move || {
                    let files = dropped.get();
                    if files.is_empty() {
                        self.subtitle.clone()
                    } else {
                        SharedString::from(format!("已接收 {} 个文件", files.len()))
                    }
                })
                .text_size(px(12.0))
                .font_family(move || theme().typography.font_mono)
                .tabular_nums()
                .text_color(move || theme().colors.on_surface_muted),
            )
            .child(dynamic(move || {
                let files = dropped.get();
                if files.is_empty() {
                    return view().into_element();
                }
                let mut list = view()
                    .flex_col()
                    .w_full()
                    .max_w(px(420.0))
                    .pt(px(8.0))
                    .gap(px(6.0));
                let hidden_count = files.len().saturating_sub(max_visible);
                for (idx, uri) in files.iter().take(max_visible).enumerate() {
                    let name = SharedString::from(display_filename(uri));
                    list = list.child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .h(px(32.0))
                            .px(px(10.0))
                            .gap(px(8.0))
                            .rounded(move || theme().radii.sm)
                            .bg(move || theme().colors.surface_sunken)
                            .border_1()
                            .border_color(move || theme().colors.border)
                            .on_press(|| {})
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        icon(Lucide::FileText)
                                            .size(px(13.0))
                                            .text_color(move || theme().colors.on_surface_muted),
                                    )
                                    .child(
                                        text(name)
                                            .text_size(px(12.0))
                                            .font_family(move || theme().typography.font_mono)
                                            .text_color(move || theme().colors.on_surface),
                                    ),
                            )
                            .child(
                                nsh_base::button()
                                    .accessibility_label(Some(SharedString::new_static("Remove file")))
                                    .w(px(20.0))
                                    .h(px(20.0))
                                    .rounded(move || theme().radii.xs)
                                    .items_center()
                                    .justify_center()
                                    .cursor(Cursor::Pointer)
                                    .hover(|s| s.bg(move || theme().colors.surface_hover))
                                    .focus_visible(|s| {
                                        s.ring(px(2.0))
                                            .ring_color(move || theme().colors.accent_halo)
                                    })
                                    .on_press(move || {
                                        let mut next = dropped.get_untracked();
                                        if idx < next.len() {
                                            next.remove(idx);
                                            dropped.set(next);
                                        }
                                    })
                                    .child(
                                        icon(Lucide::X)
                                            .size(px(12.0))
                                            .text_color(move || theme().colors.on_surface_muted),
                                    ),
                            ),
                    );
                }
                if hidden_count > 0 {
                    list = list.child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .gap(px(6.0))
                            .pt(px(4.0))
                            .child(
                                icon(Lucide::Ellipsis)
                                    .size(px(13.0))
                                    .text_color(move || theme().colors.on_surface_muted),
                            )
                            .child(
                                text(SharedString::from(format!("还有 {hidden_count} 个文件")))
                                    .text_size(px(11.0))
                                    .font_family(move || theme().typography.font_mono)
                                    .tabular_nums()
                                    .text_color(move || theme().colors.on_surface_muted),
                            ),
                    );
                }
                list.into_element()
            }));

        if let Some(cb) = on_browse {
            zone = zone.on_press(move || cb());
        }

        zone.into_element()
    }
}