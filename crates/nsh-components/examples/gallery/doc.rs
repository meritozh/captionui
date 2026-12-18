//! Shared documentation layout helpers for the `nsh-components` gallery docs.

use nsh_components::prelude::*;
use nsh_core::prelude::*;

/// Standard component documentation page wrapper with breadcrumb, heading,
/// one-sentence description, and 1px hairline rule.
pub fn doc_page(
    category: &'static str,
    title: &'static str,
    summary: &'static str,
    on_home: impl Fn() + 'static,
    sections: Vec<AnyElement>,
) -> AnyElement {
    let mut col = view()
        .flex_col()
        .w_full()
        .max_w(px(860.0))
        .p(px(36.0))
        .gap(px(28.0))
        .child(
            view()
                .flex_col()
                .gap(px(10.0))
                .child(Breadcrumb::new(vec![
                    BreadcrumbItem::link("nsh-components", on_home),
                    BreadcrumbItem::current(category),
                    BreadcrumbItem::current(title),
                ]))
                .child(
                    text(title)
                        .text_size(px(28.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().colors.on_surface),
                )
                .child(
                    text(summary)
                        .text_size(px(13.0))
                        .text_color(move || theme().colors.on_surface_secondary),
                ),
        )
        .child(Divider::horizontal());

    for sec in sections {
        col = col.child(sec);
    }

    col.into_element()
}

/// One labeled interactive preview specimen box inside a component doc page.
pub fn specimen(
    title: &'static str,
    meta: &'static str,
    content: impl IntoElement,
) -> AnyElement {
    view()
        .flex_col()
        .w_full()
        .gap(px(12.0))
        .child(
            view()
                .flex_row()
                .items_baseline()
                .justify_between()
                .child(
                    text(title)
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().colors.on_surface),
                )
                .child(
                    text(meta)
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .letter_spacing(px(1.0))
                        .text_color(move || theme().colors.on_surface_muted),
                ),
        )
        .child(
            view()
                .flex_col()
                .w_full()
                .p(px(24.0))
                .gap(px(16.0))
                .rounded(move || theme().radii.lg)
                .bg(move || theme().colors.surface_raised)
                .border_1()
                .border_color(move || theme().colors.border)
                .shadow(Theme::card_shadows())
                .child(content),
        )
        .into_element()
}

/// Open-canvas specimen (no raised card wrapper) for components that shine on
/// bare porcelain ivory / velvet ink (Card, Table, StatStrip, Accordion, etc.).
pub fn open_specimen(
    title: &'static str,
    meta: &'static str,
    content: impl IntoElement,
) -> AnyElement {
    view()
        .flex_col()
        .w_full()
        .gap(px(12.0))
        .child(
            view()
                .flex_row()
                .items_baseline()
                .justify_between()
                .child(
                    text(title)
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().colors.on_surface),
                )
                .child(
                    text(meta)
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .letter_spacing(px(1.0))
                        .text_color(move || theme().colors.on_surface_muted),
                ),
        )
        .child(content)
        .into_element()
}

/// Small vertical caption + element cell for side-by-side variant rows.
pub fn labeled(caption: &'static str, el: impl IntoElement) -> AnyElement {
    view()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .child(el)
        .child(
            text(caption)
                .text_size(px(10.0))
                .font_family(move || theme().typography.font_mono)
                .letter_spacing(px(0.6))
                .text_color(move || theme().colors.on_surface_muted),
        )
        .into_element()
}

/// Standard copyable Rust usage section at the end of a doc page.
pub fn usage(snippet: &'static str) -> AnyElement {
    view()
        .flex_col()
        .w_full()
        .gap(px(10.0))
        .child(
            text("Usage")
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().colors.on_surface),
        )
        .child(CodeBlock::new(snippet).title("RUST"))
        .into_element()
}