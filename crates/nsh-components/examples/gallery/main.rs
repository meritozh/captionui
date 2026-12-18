//! Component Library Documentation app for `nsh-components`.
//!
//! Each component has its own dedicated documentation page showing all
//! variants, sizes, interactive states, and a copyable Rust usage snippet.
//!
//! Run with:
//! ```bash
//! cargo run -p nsh-components --example gallery
//! ```

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

mod doc;
mod pages;

use nsh_components::prelude::*;
use nsh_core::{
    desktop::{TitleBarOptions, TitleBarStyle, WindowAttributes},
    element::{Root, desktop::window as app_window},
    prelude::*,
};

use pages::{CATALOG, CATEGORIES, DocId};

const APP_ID: &str = "io.augite.nsh-components.docs";

#[component]
pub fn DocsApp() -> impl IntoElement {
    let mut bar = TitleBarOptions::default();
    bar.style = TitleBarStyle::Hidden;
    bar.height = Some(px(46.0));
    bar.controls_offset = Some(Point::new(px(16.0), px(15.0)));

    let mut attributes = WindowAttributes::default();
    attributes.title = Some("NSH Components · Documentation".to_owned());
    attributes.title_bar = Some(bar);

    app_window()
        .id("docs")
        .default_size(Size::new(px(1180.0), px(820.0)))
        .attributes(attributes)
        .content(|| DocsShell::element(DocsShellProps {}).into_element())
}

#[derive(Debug, Clone, PartialEq, Props)]
struct DocsShellProps {}

#[component]
fn DocsShell(_props: DocsShellProps) -> impl IntoElement {
    let active_id = signal(DocId::Overview);
    let filter = signal(String::new());
    let scroll_ref = element_ref();

    let select_doc = move |id: DocId| {
        active_id.set(id);
        scroll_ref.scroll_to(point(px(0.0), px(0.0)), false);
    };

    let accents = [
        AccentPreset::KleinBlue,
        AccentPreset::Vermilion,
        AccentPreset::Forest,
        AccentPreset::Obsidian,
    ];

    // Sidebar component tree with live search filter
    let nav_list = scroll().flex_1().child(dynamic(move || {
        let q = filter.get().trim().to_lowercase();
        let mut col = view().flex_col().px(px(12.0)).pb(px(16.0)).gap(px(14.0));

        for &cat in CATEGORIES {
            let matches: Vec<_> = CATALOG
                .iter()
                .filter(|entry| {
                    entry.category == cat
                        && (q.is_empty()
                            || entry.name.to_lowercase().contains(&q)
                            || entry.keywords.to_lowercase().contains(&q)
                            || entry.category.to_lowercase().contains(&q))
                })
                .collect();

            if matches.is_empty() {
                continue;
            }

            let mut group = view().flex_col().gap(px(2.0)).child(
                view().px(px(10.0)).py(px(4.0)).child(
                    text(cat)
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .font_weight(FontWeight::MEDIUM)
                        .letter_spacing(px(1.1))
                        .text_color(move || theme().colors.on_surface_muted),
                ),
            );

            for entry in matches {
                let id = entry.id;
                let row = view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .h(px(30.0))
                    .px(px(10.0))
                    .rounded(move || theme().radii.sm)
                    .cursor(Cursor::Pointer)
                    .transition_colors()
                    .duration(move || theme().motion.state_change_ms)
                    .bg(move || {
                        if active_id.get() == id {
                            theme().colors.surface_hover
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .hover(move |s| {
                        s.bg(move || {
                            if active_id.get() == id {
                                theme().colors.surface_hover
                            } else {
                                AdaptiveColor::new(rgba(0x1415180A), rgba(0xF0EFEA0A))
                            }
                        })
                    })
                    .on_press(move || select_doc(id))
                    .child(
                        text(entry.name)
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                let c = theme().colors;
                                if active_id.get() == id {
                                    c.on_surface
                                } else {
                                    c.on_surface_secondary
                                }
                            }),
                    )
                    .child(when(
                        move || active_id.get() == id,
                        || StatusDot::new(DotTone::Accent).into_element(),
                    ));
                group = group.child(row);
            }

            col = col.child(group);
        }

        col.into_element()
    }));

    // Compact accent dot bar + Light/Dark toggle in sidebar footer
    let mut accent_dots = view().flex_row().items_center().gap(px(6.0));
    for preset in accents {
        let swatch = ThemeColors::with_accent(preset).accent;
        accent_dots = accent_dots.child(
            view()
                .w(px(22.0))
                .h(px(22.0))
                .rounded(px(9999.0))
                .items_center()
                .justify_center()
                .border_1()
                .cursor(Cursor::Pointer)
                .border_color(move || {
                    if theme().accent_preset == preset {
                        theme().colors.on_surface
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
                .on_press(move || set_accent_preset(preset))
                .child(view().w(px(12.0)).h(px(12.0)).rounded(px(9999.0)).bg(swatch)),
        );
    }

    let sidebar = view()
        .flex_col()
        .w(px(244.0))
        .h_full()
        .bg(move || theme().colors.surface_sunken)
        .border_r_1()
        .border_color(move || theme().colors.border)
        .child(
            view()
                .h(px(46.0))
                .pl(px(84.0))
                .pr(px(14.0))
                .flex_row()
                .items_center()
                .justify_end()
                .child(
                    text("MONOGRAPH DOCS")
                        .text_size(px(10.0))
                        .font_family(move || theme().typography.font_mono)
                        .letter_spacing(px(1.1))
                        .text_color(move || theme().colors.on_surface_muted),
                ),
        )
        .child(
            view()
                .px(px(12.0))
                .pb(px(12.0))
                .child(SearchInput::new(filter).placeholder("筛选 50 个组件...")),
        )
        .child(nav_list)
        .child(
            view()
                .flex_col()
                .gap(px(10.0))
                .p(px(12.0))
                .border_t_1()
                .border_color(move || theme().colors.border)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            text("ACCENT")
                                .text_size(px(10.0))
                                .font_family(move || theme().typography.font_mono)
                                .letter_spacing(px(1.0))
                                .text_color(move || theme().colors.on_surface_muted),
                        )
                        .child(accent_dots),
                )
                .child(
                    Button::new("切换浅色 / 深色")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_press(|| {
                            let next = if dark() {
                                Appearance::Light
                            } else {
                                Appearance::Dark
                            };
                            set_color_scheme(next);
                        }),
                ),
        );

    let topbar = view()
        .h(px(46.0))
        .px(px(36.0))
        .flex_row()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(move || theme().colors.border_subtle)
        .child(
            text(move || {
                let id = active_id.get();
                let entry = CATALOG.iter().find(|e| e.id == id).unwrap_or(&CATALOG[0]);
                SharedString::from(format!("{} / {}", entry.category, entry.name))
            })
            .text_size(px(11.0))
            .font_family(move || theme().typography.font_mono)
            .letter_spacing(px(0.8))
            .text_color(move || theme().colors.on_surface_muted),
        )
        .child(
            text(move || SharedString::from(format!("ACCENT · {}", theme().accent_preset.label())))
                .text_size(px(10.0))
                .font_family(move || theme().typography.font_mono)
                .letter_spacing(px(1.0))
                .text_color(move || theme().colors.on_surface_muted),
        );

    let main_area = view()
        .flex_col()
        .flex_1()
        .h_full()
        .overflow_hidden()
        .child(topbar)
        .child(
            scroll()
                .flex_1()
                .element_ref(&scroll_ref)
                .child(dynamic(move || {
                    pages::render(active_id.get(), move || select_doc(DocId::Overview))
                })),
        );

    view()
        .flex_row()
        .w_full()
        .h_full()
        .bg(move || theme().colors.surface)
        .child(sidebar)
        .child(main_area)
}

fn main() -> Result<std::process::ExitCode, Box<dyn std::error::Error>> {
    let root = Root::of::<DocsApp>().app_id(APP_ID);
    Ok(std::process::Termination::report(platform::run_app(
        platform::AppSource::Rust(root),
        platform::AppOptions {
            app_id: APP_ID.into(),
            title: "NSH Components · Documentation".into(),
            size: (1180, 820),
            ..Default::default()
        },
    )))
}