//! The docs window: Observable Plot's documentation, ported to Native Shell (NSH).
//!
//! Every example of the Features, Marks, Transforms and Interactions pages is
//! rendered as a live, interactive [`RetainedPlot`]. Each chart's static layer
//! is memoized on a native Canvas 2D surface so moving the pointer across a
//! page never re-runs transforms or re-records static geometry. Charts fill in
//! progressively across frames (`next_frame`) so switching pages is instant.

use std::rc::Rc;
use std::time::{Duration, Instant};

use nsh_base::theme;
use nsh_core::{
    desktop::{TitleBarOptions, TitleBarStyle, WindowAttributes},
    element::{Root, desktop::window as app_window},
    prelude::*,
};
use nsh_plot::RetainedPlot;

use crate::examples::{self, Example};

/// Application bundle / window identifier.
pub const APP_ID: &str = "io.augite.nsh-plot";

/// Plot's default width, which the docs' examples are drawn at.
const WIDTH: f32 = 640.;

/// Maximum time spent building charts per frame before yielding.
const BUILD_BUDGET: Duration = Duration::from_millis(8);

/// Placeholder height while a chart slot is queued to build.
const PLACEHOLDER_HEIGHT: f32 = 220.;

/// The docs' sections, in sidebar order.
const SECTIONS: [(&str, &str); 4] = [
    ("features", "Features"),
    ("marks", "Marks"),
    ("transforms", "Transforms"),
    ("interactions", "Interactions"),
];

/// One docs page: its section, file name and title.
#[derive(Clone, PartialEq)]
struct Page {
    section: &'static str,
    page: String,
    title: String,
}

/// One example slot on the active page.
#[derive(Clone)]
struct Slot {
    heading: Option<String>,
    code: String,
    example: Option<usize>,
    chart: Option<(RetainedPlot, f32)>,
}

impl PartialEq for Slot {
    fn eq(&self, other: &Self) -> bool {
        self.heading == other.heading
            && self.code == other.code
            && self.example == other.example
            && self.chart.as_ref().map(|(_, h)| h.to_bits())
                == other.chart.as_ref().map(|(_, h)| h.to_bits())
    }
}

/// Strip MDX tags (`<VersionBadge ... />`) and heading anchors (`{#id}`)
/// so sidebar items and section headings show clean plain text.
fn clean_doc_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    let mut in_anchor = false;
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_tag {
            if ch == '>' {
                in_tag = false;
            }
            continue;
        }
        if in_anchor {
            if ch == '}' {
                in_anchor = false;
            }
            continue;
        }
        if ch == '<' {
            in_tag = true;
            continue;
        }
        if ch == '{' && chars.peek() == Some(&'#') {
            in_anchor = true;
            continue;
        }
        out.push(ch);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn collect_pages() -> Vec<Page> {
    let mut pages: Vec<Page> = Vec::new();
    for (section, _) in SECTIONS {
        for doc in examples::docs().iter().filter(|doc| doc.section == section) {
            if !pages
                .iter()
                .any(|page| page.section == section && page.page == doc.page)
            {
                pages.push(Page {
                    section,
                    page: doc.page.clone(),
                    title: clean_doc_text(&doc.page_title),
                });
            }
        }
    }
    pages
}

fn slots_for_page(page: &Page, all_examples: &[Example]) -> Vec<Slot> {
    examples::docs()
        .iter()
        .filter(|doc| doc.section == page.section && doc.page == page.page)
        .map(|doc| Slot {
            heading: doc.heading.as_deref().map(clean_doc_text).filter(|s| !s.is_empty()),
            code: doc.code.clone(),
            example: all_examples.iter().position(|e| {
                e.section == doc.section && e.page == doc.page && e.index == doc.index
            }),
            chart: None,
        })
        .collect()
}

/// Construct the desktop [`Root`] with default NSH design tokens.
pub fn app_root() -> Result<Root, &'static str> {
    let tokens = nsh_base::tokens_of(None).map_err(|_| "failed to load default NSH theme")?;
    Ok(Root::of::<App>().app_id(APP_ID).tokens(tokens))
}

/// Root NSH application component hosting the gallery window.
#[component]
pub fn App() -> impl IntoElement {
    let mut bar = TitleBarOptions::default();
    bar.style = TitleBarStyle::Hidden;
    bar.height = Some(px(48.0));
    bar.controls_offset = Some(Point::new(px(16.0), px(16.0)));

    let mut attributes = WindowAttributes::default();
    attributes.title = Some("NSH Plot · Gallery".to_owned());
    attributes.title_bar = Some(bar);

    app_window()
        .id("main")
        .default_size(Size::new(px(1180.0), px(820.0)))
        .attributes(attributes)
        .content(|| DocsView::element(DocsViewProps {}).into_element())
}

#[derive(Debug, Clone, PartialEq, Props)]
struct DocsViewProps {}

#[component]
fn DocsView(_props: DocsViewProps) -> impl IntoElement {
    let all_examples = Rc::new(examples::examples());
    let pages = Rc::new(collect_pages());

    let selected = signal(0usize);
    let generation = signal(0u64);
    let slots = signal(slots_for_page(&pages[0], &all_examples));
    let content_scroll = element_ref();

    // Switch page and kick off progressive chunked chart construction.
    let select_page = {
        let pages = pages.clone();
        let all_examples = all_examples.clone();
        move |index: usize| {
            selected.set(index);
            content_scroll.scroll_to(point(px(0.0), px(0.0)), false);
            let next_gen = generation.get_untracked().wrapping_add(1);
            generation.set(next_gen);
            slots.set(slots_for_page(&pages[index], &all_examples));
        }
    };

    // Progressive per-frame builder so switching pages paints immediately and
    // fills in charts within the 8ms frame budget.
    {
        let all_examples = all_examples.clone();
        effect(move || {
            let current_gen = generation.get();
            let examples_ref = all_examples.clone();
            spawn(async move {
                loop {
                    if generation.get_untracked() != current_gen {
                        break;
                    }
                    let start = Instant::now();
                    let mut built_any = false;
                    let mut remaining = false;
                    let mut current = slots.get_untracked();
                    for slot in current.iter_mut() {
                        if slot.chart.is_some() {
                            continue;
                        }
                        let Some(idx) = slot.example else {
                            continue;
                        };
                        if start.elapsed() >= BUILD_BUDGET && built_any {
                            remaining = true;
                            break;
                        }
                        let example = &examples_ref[idx];
                        let plot = (example.build)()
                            .id(SharedString::from(example.id()))
                            .retained();
                        let height = plot.natural_height(WIDTH);
                        slot.chart = Some((plot, height));
                        built_any = true;
                    }
                    if generation.get_untracked() != current_gen {
                        break;
                    }
                    if built_any {
                        slots.set(current);
                    }
                    if !remaining {
                        break;
                    }
                    next_frame().await;
                }
            });
        });
    }

    // Sidebar navigation with collapsible category groups.
    let sidebar = {
        let pages = pages.clone();
        let select_page = select_page.clone();
        let mut nav = view().flex_col().gap(px(4.0)).p(px(8.0));

        for (sec_idx, (section, label)) in SECTIONS.into_iter().enumerate() {
            let section_pages: Vec<(usize, String)> = pages
                .iter()
                .enumerate()
                .filter(|(_, p)| p.section == section)
                .map(|(i, p)| (i, p.title.clone()))
                .collect();
            let count_label = SharedString::from(section_pages.len().to_string());
            // Expand the initial active section (Features) by default; keep
            // other categories collapsed so all four groups fit at a glance.
            let is_open = signal(sec_idx == 0);

            let header = view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(8.0))
                .py(px(6.0))
                .rounded(px(6.0))
                .cursor(Cursor::Pointer)
                .accessible(true)
                .role(AccessibilityRole::Button)
                .label(label)
                .hover(|s| s.bg(move || theme().secondary))
                .on_press(move || {
                    is_open.set(!is_open.get_untracked());
                })
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            view().w(px(12.0)).items_center().child(
                                text(move || {
                                    if is_open.get() {
                                        SharedString::new_static("▾")
                                    } else {
                                        SharedString::new_static("▸")
                                    }
                                })
                                .text_xs()
                                .text_color(move || theme().muted_foreground),
                            ),
                        )
                        .child(
                            text(label)
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || theme().foreground),
                        ),
                )
                .child(
                    text(count_label)
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                );

            let select_for_section = select_page.clone();
            let items = when(
                move || is_open.get(),
                move || {
                    let mut group = view().flex_col().gap(px(2.0)).pl(px(16.0)).pt(px(2.0));
                    for (index, title) in &section_pages {
                        let index = *index;
                        let title = title.clone();
                        let on_pick = select_for_section.clone();
                        group = group.child(
                            view()
                                .px(px(10.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .cursor(Cursor::Pointer)
                                .bg(move || {
                                    if selected.get() == index {
                                        theme().accent
                                    } else {
                                        AdaptiveColor::TRANSPARENT
                                    }
                                })
                                .hover(|s| s.bg(move || theme().secondary))
                                .on_press(move || on_pick(index))
                                .child(
                                    text(title)
                                        .text_sm()
                                        .text_color(move || {
                                            if selected.get() == index {
                                                theme().accent_foreground
                                            } else {
                                                theme().foreground
                                            }
                                        }),
                                ),
                        );
                    }
                    group.into_element()
                },
            );

            nav = nav.child(view().flex_col().child(header).child(items));
        }

        // Appearance toggle button in the sidebar footer.
        let appearance_toggle = view()
            .p(px(10.0))
            .border_t_1()
            .border_color(move || theme().border)
            .child(
                view()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(move || theme().secondary)
                    .cursor(Cursor::Pointer)
                    .on_press(|| {
                        let next = if dark() {
                            Appearance::Light
                        } else {
                            Appearance::Dark
                        };
                        set_color_scheme(next);
                    })
                    .child(
                        text(move || {
                            if dark() {
                                SharedString::new_static("Switch to Light Mode")
                            } else {
                                SharedString::new_static("Switch to Dark Mode")
                            }
                        })
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().secondary_foreground),
                    ),
            );

        view()
            .flex_col()
            .w(px(236.0))
            .h_full()
            .bg(move || theme().sidebar)
            .border_r_1()
            .border_color(move || theme().border)
            .child(
                // Header below macOS traffic lights.
                view()
                    .h(px(48.0))
                    .pl(px(84.0))
                    .pr(px(12.0))
                    .items_center()
                    .flex_row()
                    .border_b_1()
                    .border_color(move || theme().border)
                    .child(
                        text("nsh-plot")
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || theme().foreground),
                    ),
            )
            .child(scroll().flex_1().child(nav))
            .child(appearance_toggle)
    };

    // Main content column.
    let content = {
        let pages = pages.clone();
        view()
            .flex_col()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .bg(move || theme().background)
            .child(
                // Top title bar aligned with hidden titlebar height.
                view()
                    .h(px(48.0))
                    .px(px(24.0))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(move || theme().border)
                    .child(
                        text(move || SharedString::from(pages[selected.get()].title.clone()))
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || theme().foreground),
                    )
                    .child(
                        text("Observable Plot · NSH")
                            .text_xs()
                            .text_color(move || theme().muted_foreground),
                    ),
            )
            .child(
                scroll().flex_1().element_ref(&content_scroll).child(
                    view()
                        .flex_col()
                        .p(px(24.0))
                        .gap(px(28.0))
                        .child(dynamic(move || {
                            let current = slots.get();
                            let mut list = view().flex_col().gap(px(28.0));
                            for slot in current {
                                let chart_box: AnyElement = match (slot.chart, slot.example) {
                                    (Some((plot, height)), _) => view()
                                        .w(px(WIDTH + 24.0))
                                        .p(px(12.0))
                                        .rounded(px(10.0))
                                        .bg(move || theme().card)
                                        .border_1()
                                        .border_color(move || theme().border)
                                        .child(
                                            view()
                                                .w(px(WIDTH))
                                                .h(px(height))
                                                .child(plot),
                                        )
                                        .into_element(),
                                    (None, Some(_)) => view()
                                        .w(px(WIDTH + 24.0))
                                        .h(px(PLACEHOLDER_HEIGHT))
                                        .rounded(px(10.0))
                                        .bg(move || theme().secondary)
                                        .opacity(0.5)
                                        .into_element(),
                                    (None, None) => view()
                                        .child(
                                            text("Not ported yet.")
                                                .text_sm()
                                                .text_color(move || theme().muted_foreground),
                                        )
                                        .into_element(),
                                };

                                let mut card = view().flex_col().gap(px(8.0));
                                if let Some(heading) = slot.heading {
                                    card = card.child(
                                        text(heading)
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || theme().foreground),
                                    );
                                }
                                card = card
                                    .child(chart_box)
                                    .child(
                                        view()
                                            .w(px(WIDTH + 24.0))
                                            .p(px(12.0))
                                            .rounded(px(8.0))
                                            .bg(move || theme().secondary)
                                            .child(
                                                text(slot.code)
                                                    .text_xs()
                                                    .font_family("Menlo")
                                                    .text_color(move || theme().muted_foreground),
                                            ),
                                    );
                                list = list.child(card);
                            }
                            list.into_element()
                        })),
                ),
            )
    };

    view()
        .flex_row()
        .size_full()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .child(sidebar)
        .child(content)
}