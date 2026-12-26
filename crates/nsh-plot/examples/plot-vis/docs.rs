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
use nsh_plot::{PlotTheme, RetainedPlot};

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
    chart: Option<(Rc<RetainedPlot>, f32)>,
}

impl PartialEq for Slot {
    fn eq(&self, other: &Self) -> bool {
        self.heading == other.heading
            && self.code == other.code
            && self.example == other.example
            && match (&self.chart, &other.chart) {
                (None, None) => true,
                (Some((a, h)), Some((b, k))) => Rc::ptr_eq(a, b) && h.to_bits() == k.to_bits(),
                _ => false,
            }
    }
}

const PAD: f32 = 12.;
const CARD_WIDTH: f32 = WIDTH + 2. * PAD;
const MAX_HEIGHT: f32 = 2800.;
const MAX_CARDS: usize = 6;

// Measure once when loading a page, then use the same visual lines for
// both card layout and painting. Split only at UTF-8 boundaries.
fn wrap_code(code: &str) -> String {
    let font = nsh_plot::paint::FontSpec::new("Menlo");
    let mut lines = Vec::new();
    for mut line in code.lines() {
        while nsh_plot::paint::measure_text_metrics(line, 12., &font).0 > WIDTH {
            let ends: Vec<_> = line.char_indices().skip(1).map(|(i, _)| i).collect();
            if ends.is_empty() {
                break;
            }
            let n = ends.partition_point(|&i| {
                nsh_plot::paint::measure_text_metrics(&line[..i], 12., &font).0 <= WIDTH
            });
            let (head, tail) = line.split_at(ends[n.saturating_sub(1)]);
            lines.push(head);
            line = tail;
        }
        lines.push(line);
    }
    lines.join("\n")
}

fn build_batch(slots: &mut [Slot], examples: &[Example], budget: Duration) -> (bool, bool) {
    let start = Instant::now();
    let mut built = 0;
    for slot in slots {
        if slot.chart.is_some() {
            continue;
        }
        let Some(idx) = slot.example else { continue };
        if built > 0 && start.elapsed() >= budget {
            return (built > 0, true);
        }
        let example = &examples[idx];
        let plot = (example.build)()
            .id(SharedString::from(example.id()))
            .retained();
        let height = plot.natural_height(WIDTH);
        slot.chart = Some((Rc::new(plot), height));
        built += 1;
    }
    (built > 0, false)
}

impl Slot {
    fn plot_y(&self) -> f32 {
        PAD + if self.heading.is_some() { 26. } else { 0. }
    }

    fn plot_height(&self) -> f32 {
        if self.example.is_none() {
            return 24.;
        }
        self.chart.as_ref().map_or(PLACEHOLDER_HEIGHT, |(_, h)| *h)
    }

    fn height(&self) -> f32 {
        self.plot_y()
            + self.plot_height()
            + PAD
            + 8.
            + 24.
            + 16. * self.code.lines().count() as f32
            + 28.
    }
}

#[derive(Clone, PartialEq)]
struct Chunk {
    key: (u64, usize),
    height: f32,
    cards: Vec<(f32, Slot)>,
}

fn chunks(page: u64, slots: Vec<Slot>) -> Vec<Chunk> {
    let mut result = Vec::<Chunk>::new();
    for slot in slots {
        let height = slot.height();
        // A single tall tree can exceed a backing store. Replay the same
        // cached drawing at successive offsets, clipped by each canvas.
        if height > MAX_HEIGHT {
            for part in 0..(height / MAX_HEIGHT).ceil() as usize {
                let offset = part as f32 * MAX_HEIGHT;
                result.push(Chunk {
                    key: (page, result.len()),
                    height: (height - offset).min(MAX_HEIGHT),
                    cards: vec![(-offset, slot.clone())],
                });
            }
            continue;
        }
        if result
            .last()
            .is_none_or(|c| c.cards.len() == MAX_CARDS || c.height + height > MAX_HEIGHT)
        {
            result.push(Chunk {
                key: (page, result.len()),
                height: 0.,
                cards: Vec::new(),
            });
        }
        let chunk = result.last_mut().unwrap();
        chunk.cards.push((chunk.height, slot));
        chunk.height += height;
    }
    result
}

fn card_plot_theme(colors: &nsh_base::Theme, is_dark: bool) -> PlotTheme {
    let mut plot_theme = PlotTheme::from_theme(colors, is_dark);
    // Charts in the docs gallery sit on `colors.card`, so `var(--vp-c-bg*)`
    // halos and strokes must match the card surface rather than the outer page.
    plot_theme.background = if is_dark {
        colors.card.dark
    } else {
        colors.card.light
    };
    plot_theme
}

fn paint_chunk(chunk: &Chunk, colors: &nsh_base::Theme, is_dark: bool, ratio: f32) -> Painter {
    let plot_theme = card_plot_theme(colors, is_dark);
    let resolve = |c: AdaptiveColor| if is_dark { c.dark } else { c.light };
    let mut p = Painter::new();
    for (top, slot) in &chunk.cards {
        let y = top + slot.plot_y();
        let h = slot.plot_height();
        if let Some(heading) = &slot.heading {
            p = p
                .font("600 14px sans-serif")
                .fill_style(plot_theme.title)
                .fill_text_max_width(heading, 0., top + 16., px(CARD_WIDTH));
        }
        let rect = |top, height| {
            Bounds::new(
                point(px(0.5), px(top)),
                Size::new(px(CARD_WIDTH - 1.), px(height)),
            )
        };
        if let Some((plot, _)) = &slot.chart {
            let size = Size::new(px(WIDTH), px(h));
            let drawing = plot.cached_drawing(size, &plot_theme, ratio);
            p = p
                .save()
                .translate(PAD, y)
                .begin_path()
                .rect(Bounds::new(point(px(0.), px(0.)), size))
                .clip()
                .begin_path();
            for op in &drawing.ops {
                p = p.op(op.clone());
            }
            p = p.restore();
        } else if slot.example.is_none() {
            p = p
                .font("14px sans-serif")
                .fill_style(plot_theme.label)
                .fill_text("Not ported yet.", PAD, y + 16.);
        }
        // Blend marks against each other on transparent pixels before
        // compositing the card beneath them, including in Dark.
        p = p
            .save()
            .composite(nsh_core::canvas::Composite::DestinationOver)
            .begin_path()
            .round_rect(rect(y - PAD, h + PAD * 2.), px(10.))
            .fill_style(resolve(if slot.chart.is_some() {
                colors.card
            } else {
                colors.secondary
            }))
            .fill()
            .restore()
            .stroke_style(resolve(colors.border))
            .stroke();
        let code_y = y + h + PAD + 8.;
        p = p
            .begin_path()
            .round_rect(rect(code_y, top + slot.height() - 28. - code_y), px(8.))
            .fill_style(resolve(colors.secondary))
            .fill()
            .font("12px Menlo")
            .fill_style(resolve(colors.muted_foreground));
        for (i, line) in slot.code.lines().enumerate() {
            p = p.fill_text(line, PAD, code_y + 24. + i as f32 * 16.);
        }
    }
    p
}

// Each keeps the native nodes for a stable key and publishes only changed
// rows to their ReadSignals. Building in order fixes completed chunk boundaries.
fn chunk_list(slots: Signal<Vec<Slot>>, generation: Signal<u64>) -> AnyElement {
    each(
        move || chunks(generation.get(), slots.get()),
        |chunk| chunk.key,
        |row, _| chunk_view(row),
    )
}

fn chunk_view(chunk: ReadSignal<Chunk>) -> Vec<AnyElement> {
    // Key hover by `Rc::as_ptr` of the RetainedPlot so progressive frontier
    // reflows never paint stale matches onto a different card at the same index.
    let hover = signal(None::<(usize, Vec<nsh_plot::PointerMatch>)>);
    // Row signals may already be disposed when the owner runs cleanup.
    let active = Rc::new(std::cell::Cell::new(None::<Rc<RetainedPlot>>));
    let pending = active.clone();
    cleanup(move || {
        if let Some(plot) = pending.take() {
            plot.emit_hover_matches(&[]);
        }
    });
    let update_hover = move |pos: Option<Point<Points>>| {
        chunk.with(|c| {
            let next = pos.and_then(|pos| {
                c.cards.iter().find_map(|(top, slot)| {
                    let (plot, h) = slot.chart.as_ref()?;
                    let local = point(pos.x - px(PAD), pos.y - px(top + slot.plot_y()));
                    if !(0.0..WIDTH).contains(&local.x.0)
                        || !(0.0..*h).contains(&local.y.0)
                        || !plot.has_pointer_marks()
                    {
                        return None;
                    }
                    let matches = plot.pointer_hit_test(local);
                    (!matches.is_empty()).then_some((Rc::as_ptr(plot) as usize, matches))
                })
            });
            let old = hover.get_untracked();
            if next == old {
                return;
            }
            if let Some((old_id, _)) = old
                && next.as_ref().map(|m| m.0) != Some(old_id)
                && let Some(plot) = active.take()
            {
                plot.emit_hover_matches(&[]);
            }
            if let Some((plot_id, matches)) = &next
                && let Some((plot, _)) = c
                    .cards
                    .iter()
                    .filter_map(|(_, s)| s.chart.as_ref())
                    .find(|(p, _)| Rc::as_ptr(p) as usize == *plot_id)
            {
                active.set(Some(plot.clone()));
                plot.emit_hover_matches(matches);
            }
            hover.set(next);
        });
    };
    let height = move || chunk.with(|c| px(c.height));
    let base = canvas(move || chunk.with(|c| paint_chunk(c, &theme(), dark(), pixel_ratio())))
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || {
            chunk.with(|c| {
                SharedString::from(
                    c.cards
                        .iter()
                        .flat_map(|(_, s)| s.heading.iter().chain(std::iter::once(&s.code)))
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("\n"),
                )
            })
        })
        .w(px(CARD_WIDTH))
        .h(height);
    // Stack the sibling overlay over the base without a native wrapper.
    let overlay = when(
        move || {
            chunk.with(|c| {
                c.cards
                    .iter()
                    .any(|(_, s)| s.chart.as_ref().is_some_and(|(p, _)| p.has_pointer_marks()))
            })
        },
        move || {
            let on_move = update_hover.clone();
            let on_leave = update_hover.clone();
            canvas(move || {
                let mut p = Painter::new();
                let Some((plot_id, matches)) = hover.get() else {
                    return p;
                };
                chunk.with(|chunk| {
                    if let Some((top, slot, plot, h)) = chunk.cards.iter().find_map(|(top, slot)| {
                        let (plot, h) = slot.chart.as_ref()?;
                        (Rc::as_ptr(plot) as usize == plot_id).then_some((top, slot, plot, h))
                    }) {
                        let y = top + slot.plot_y();
                        let plot_theme = card_plot_theme(&theme(), dark());
                        let overlay = plot.paint_pointer_matches(
                            &matches,
                            &plot_theme,
                            pixel_ratio(),
                        );
                        p = p
                            .save()
                            .translate(PAD, y)
                            .begin_path()
                            .rect(Bounds::new(
                                point(px(0.), px(0.)),
                                Size::new(px(WIDTH), px(*h)),
                            ))
                            .clip()
                            .begin_path();
                        for op in overlay.finish().ops {
                            p = p.op(op);
                        }
                        return p.restore();
                    }
                    p
                })
            })
            .w(px(CARD_WIDTH))
            .h(height)
            .mt(move || -height())
            .on_mouse_move(move |e: &MouseEvent| {
                if e.pressed_button.is_none() {
                    on_move(Some(e.position));
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| on_leave(None))
        },
    );
    vec![base.into_element(), overlay.into_element()]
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
            heading: doc
                .heading
                .as_deref()
                .map(clean_doc_text)
                .filter(|s| !s.is_empty()),
            code: wrap_code(&doc.code),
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
            batch(|| {
                generation.set(next_gen);
                slots.set(slots_for_page(&pages[index], &all_examples));
            });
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
                    let mut current = slots.get_untracked();
                    let (built_any, remaining) =
                        build_batch(&mut current, &examples_ref, BUILD_BUDGET);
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
                                .child(text(title).text_sm().text_color(move || {
                                    if selected.get() == index {
                                        theme().accent_foreground
                                    } else {
                                        theme().foreground
                                    }
                                })),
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
                        .child(chunk_list(slots, generation)),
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
#[cfg(test)]
#[component]
pub fn BatchFixture() -> impl IntoElement {
    let slots = signal(vec![
        Slot {
            example: Some(0),
            heading: Some("Chart".into()),
            code: "plot()".into(),
            chart: None,
        };
        30
    ]);
    view()
        .flex_col()
        .size_full()
        .child(
            view()
                .on_press(move || {
                    slots.update(|cards| {
                        let example = examples::example("marks", "fixture", 1, || {
                            nsh_plot::Plot::plot().height(400.)
                        });
                        let mut pending = &mut cards[..];
                        while pending.first().is_some_and(|s| s.chart.is_some()) {
                            pending = &mut pending[1..];
                        }
                        let count = pending.len().min(MAX_CARDS);
                        let batch = &mut pending[..count];
                        build_batch(batch, std::slice::from_ref(&example), Duration::MAX);
                    });
                })
                .child(text("Build batch")),
        )
        .child(
            view()
                .on_press(move || {
                    slots.update(|cards| {
                        let pointer = examples::examples()
                            .into_iter()
                            .find(|e| e.page == "pointer")
                            .unwrap();
                        cards[1].chart =
                            Some((Rc::new((pointer.build)().height(400.).retained()), 400.));
                        cards[29].chart = Some((
                            Rc::new(nsh_plot::Plot::plot().height(3600.).retained()),
                            3600.,
                        ));
                    });
                })
                .child(text("Add pointer and tall plot")),
        )
        .child(
            scroll()
                .flex_1()
                .child(view().flex_col().child(chunk_list(slots, signal(0)))),
        )
}

#[test]
fn multiply_marks_precede_card_backgrounds() {
    use nsh_core::canvas::{CanvasOp, Composite};
    let all = examples::examples();
    for id in [
        "transforms-group-06",
        "features-transforms-05",
        "transforms-bin-04",
        "marks-rect-05",
    ] {
        let example = all.iter().find(|e| e.id() == id).unwrap();
        let plot = (example.build)().retained();
        let h = plot.natural_height(WIDTH);
        let slot = Slot {
            heading: None,
            example: Some(0),
            code: String::new(),
            chart: Some((Rc::new(plot), h)),
        };
        for dark in [false, true] {
            for chunk in chunks(0, vec![slot.clone()]) {
                let drawing = paint_chunk(&chunk, &Default::default(), dark, 2.).finish();
                let ops = &drawing.ops;
                let blend = ops
                    .iter()
                    .position(|op| matches!(op, CanvasOp::Composite(Composite::Multiply)))
                    .expect(id);
                let card = ops
                    .iter()
                    .position(|op| matches!(op, CanvasOp::Composite(Composite::DestinationOver)))
                    .expect(id);
                assert!(blend < card, "{id}");
                // Legend swatches are legitimate plot fills. The chunk must
                // start its translated plot replay on a transparent surface.
                let replay = ops
                    .iter()
                    .position(|op| matches!(op, CanvasOp::Translate(..)))
                    .unwrap();
                assert!(replay < blend);
                assert!(
                    !ops[..replay]
                        .iter()
                        .any(|op| matches!(op, CanvasOp::Fill(..) | CanvasOp::FillRect(..))),
                    "{id}"
                );
                assert!(
                    ops[card..]
                        .iter()
                        .take_while(|op| !matches!(op, CanvasOp::Restore))
                        .any(|op| matches!(op, CanvasOp::Fill(..))),
                    "{id}"
                );
            }
        }
    }
}

#[test]
fn dark_chunk_halos_match_card_surface() {
    use nsh_core::canvas::{CanvasOp, Paint};
    let colors = nsh_base::Theme::default();
    let card_rgb = nsh_core::Color::from(colors.card.dark).0 >> 8;
    let page_rgb = nsh_core::Color::from(colors.background.dark).0 >> 8;
    assert_ne!(card_rgb, page_rgb, "dark card and page surfaces should differ");
    let all = examples::examples();
    for id in ["marks-tree-01", "marks-axis-04", "transforms-centroid-06"] {
        let example = all.iter().find(|e| e.id() == id).unwrap();
        let plot = (example.build)().retained();
        let h = plot.natural_height(WIDTH);
        let slot = Slot {
            heading: None,
            example: Some(0),
            code: String::new(),
            chart: Some((Rc::new(plot), h)),
        };
        let chunk = chunks(0, vec![slot]).into_iter().next().unwrap();
        let drawing = paint_chunk(&chunk, &colors, true, 2.).finish();
        let card_pos = drawing
            .ops
            .iter()
            .position(|op| matches!(op, CanvasOp::Composite(nsh_core::canvas::Composite::DestinationOver)))
            .unwrap();
        let mut saw_card = false;
        let mut saw_page = false;
        for op in &drawing.ops[..card_pos] {
            if let CanvasOp::FillStyle(Paint::Color(c)) | CanvasOp::StrokeStyle(Paint::Color(c)) = op {
                let rgb = c.0 >> 8;
                if rgb == card_rgb {
                    saw_card = true;
                }
                if rgb == page_rgb {
                    saw_page = true;
                }
            }
        }
        assert!(saw_card, "{id}: expected dark var(--vp-c-bg*) paints to match card surface");
        assert!(!saw_page, "{id}: dark var(--vp-c-bg*) paints leaked outer page background color");
    }
}
