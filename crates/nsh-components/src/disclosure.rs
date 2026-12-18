//! Cardless 1px-hairline [`Accordion`] backed by headless [`nsh_base::Accordion`]
//! (native spring panel reveal + full WAI-ARIA `aria-expanded` & heading roles).

use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_icon::icon;
use nsh_icon_lucide::Lucide;

use crate::theme::theme;

/// One collapsible item inside an [`Accordion`].
pub struct AccordionItem {
    title: SharedString,
    meta: Option<SharedString>,
    body: Rc<dyn Fn() -> AnyElement>,
}

impl AccordionItem {
    pub fn new<E: IntoElement>(
        title: impl Into<SharedString>,
        body: impl Fn() -> E + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            meta: None,
            body: Rc::new(move || body().into_element()),
        }
    }

    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }
}

/// Hairline-separated disclosure list backed by `nsh_base::accordion()`.
pub struct Accordion {
    items: Vec<AccordionItem>,
    open_index: Signal<Option<usize>>,
}

impl Accordion {
    pub fn new(items: Vec<AccordionItem>, open_index: Signal<Option<usize>>) -> Self {
        Self { items, open_index }
    }
}

impl IntoElement for Accordion {
    fn into_element(self) -> AnyElement {
        let open_index = self.open_index;

        let mut list = nsh_base::accordion()
            .value(move || match open_index.get() {
                Some(idx) => vec![SharedString::from(idx.to_string())],
                None => Vec::new(),
            })
            .on_change(move |vals: &Vec<SharedString>| {
                let next = vals.first().and_then(|s| s.parse::<usize>().ok());
                open_index.set(next);
            })
            .flex_col()
            .w_full()
            .border_t_1()
            .border_color(move || theme().colors.border);

        for (idx, item) in self.items.into_iter().enumerate() {
            let key = SharedString::from(idx.to_string());
            let body = item.body;
            let mut right = view().flex_row().items_center().gap(px(10.0));
            if let Some(meta) = item.meta {
                right = right.child(
                    text(meta)
                        .text_size(px(11.0))
                        .font_family(move || theme().typography.font_mono)
                        .tabular_nums()
                        .text_color(move || theme().colors.on_surface_muted),
                );
            }
            right = right.child(
                icon(move || {
                    if open_index.get() == Some(idx) {
                        Lucide::Minus
                    } else {
                        Lucide::Plus
                    }
                })
                .size(px(14.0))
                .text_color(move || theme().colors.on_surface_muted),
            );

            let trigger = nsh_base::accordion_trigger()
                .accessibility_label(Some(item.title.clone()))
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .py(px(13.0))
                .px(px(4.0))
                .cursor(Cursor::Pointer)
                .transition_colors()
                .duration(move || theme().motion.state_change_ms)
                .hover(|s| s.bg(move || theme().colors.surface_hover))
                .child(
                    text(item.title)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().colors.on_surface),
                )
                .child(right);

            let panel = nsh_base::accordion_panel()
                .child(view().px(px(4.0)).pb(px(16.0)).child(body()));

            list = list.child(
                nsh_base::accordion_item()
                    .value(key)
                    .flex_col()
                    .border_b_1()
                    .border_color(move || theme().colors.border)
                    .child(nsh_base::accordion_header().child(trigger))
                    .child(panel),
            );
        }

        list.into_element()
    }
}