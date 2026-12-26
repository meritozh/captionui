//! Headless interaction, Observable Plot parity, and gallery UI tests:
//!
//! 1. Audits each mark in 451 examples in both Light and Dark.
//! 2. Verifies exact Observable Plot interactive parity:
//!    - Static charts have `interactive() == false` (no unwanted crosshair/tooltip).
//!    - Interactive charts (`crosshair*`, `pointer*`, `tip: true`) produce
//!      non-empty pointer matches and non-empty overlay drawings when swept.
//! 3. Verifies the NSH gallery sidebar & headings contain zero raw MDX tags
//!    (`<VersionBadge .../>`) or markdown anchors (`{#...}`).

use nsh_core::prelude::{Size, point, px};
use nsh_plot::PlotTheme;

use crate::{docs, examples};

#[test]
fn sweeping_every_example_matches_observable_plot_interactivity() {
    for dark in [false, true] {
        sweep(&PlotTheme::from_theme(&nsh_base::Theme::default(), dark));
    }
}

#[test]
fn every_mark_paints_in_light_and_dark() {
    let count = crate::tools::audit_gallery(None).unwrap_or_else(|table| panic!("{table}"));
    assert_eq!(count, 902);
}

fn sweep(theme: &PlotTheme) {
    let all = examples::examples();
    let mut failures = Vec::new();
    let mut interactive_total = 0usize;
    let mut static_total = 0usize;

    for example in &all {
        let id = example.id();
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let plot = (example.build)().retained();
            let height = plot.natural_height(640.0);
            let drawing = plot.cached_drawing(Size::new(px(640.0), px(height)), theme, 2.0);
            assert!(
                !drawing.ops.is_empty(),
                "{id}: recorded zero static canvas operations"
            );

            if plot.has_pointer_marks() {
                let mut any_match = false;
                for row in 0..12 {
                    for col in 0..16 {
                        let x = 20.0 + col as f32 * (600.0 / 16.0);
                        let y = 16.0 + row as f32 * ((height - 32.0).max(12.0) / 12.0);
                        let matches = plot.pointer_hit_test(point(px(x), px(y)));
                        if !matches.is_empty() {
                            any_match = true;
                            let overlay = plot.paint_pointer_matches(&matches, theme, 2.0).finish();
                            assert!(
                                !overlay.ops.is_empty(),
                                "{id}: matched pointer mark produced zero overlay ops"
                            );
                        }
                    }
                }
                assert!(any_match, "{id}: interactive plot had zero pointer matches");
                true
            } else {
                // Static Observable Plot charts must NOT enable unwanted crosshair/tooltip.
                assert!(
                    !plot.interactive(),
                    "{id}: static chart unexpectedly enabled interaction"
                );
                false
            }
        }));
        match res {
            Ok(true) => interactive_total += 1,
            Ok(false) => static_total += 1,
            Err(_) => failures.push(id.to_string()),
        }
    }

    assert!(
        failures.is_empty(),
        "parity sweep failed on {} example(s): {failures:?}",
        failures.len()
    );
    assert_eq!(interactive_total, 25, "expected all 25 interactive Observable Plot docs examples");
    assert_eq!(static_total, all.len() - 25);
}

#[test]
fn headless_nsh_app_mounts_clean_sidebar_without_raw_version_badges() {
    let config =
        nsh_engine::EngineConfig::new(docs::app_root().expect("app_root should initialize"));
    let mut app = nsh_testing::Headless::start(config).expect("headless NSH engine should start");
    app.wait_for("nsh-plot")
        .expect("gallery sidebar header should mount");
    app.wait_for("Legends")
        .expect("cleaned Legends sidebar item should mount");
    let rendered = app.screen().texts().join("\n");
    assert!(
        !rendered.contains("<VersionBadge"),
        "raw VersionBadge tag leaked into UI:\n{rendered}"
    );
    assert!(
        !rendered.contains("{#"),
        "raw markdown anchor leaked into UI:\n{rendered}"
    );
    // Marks starts collapsed; pressing the Marks header expands it, pressing again collapses it.
    assert!(
        !rendered.contains("Bar mark"),
        "Marks section should start collapsed"
    );
    app.press("Marks")
        .expect("press Marks section header to expand");
    app.wait_for("Bar mark")
        .expect("Bar mark should appear after expanding Marks");
    app.press("Marks")
        .expect("press Marks section header to collapse");
    app.wait_for_gone("Bar mark", nsh_testing::WAIT)
        .expect("Bar mark should hide after collapsing Marks");
}

#[test]
fn headless_nsh_progressive_chunks_keep_native_layout() {
    let root = nsh_core::element::Root::of::<docs::BatchFixture>()
        .tokens(nsh_base::tokens_of(None).unwrap());
    let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(root)).unwrap();
    app.wait_for("Build batch").unwrap();
    let mut completed = Vec::new();
    for batch in 1..=5 {
        app.press("Build batch").unwrap();
        app.wait_until("batch laid out", nsh_testing::WAIT, |screen| {
            screen
                .layout_nodes()
                .iter()
                .filter(|n| n.kind == nsh_core::ViewKind::Canvas)
                .map(|n| n.bounds.size.height.0)
                .sum::<f32>()
                == 30. * 346. + batch as f32 * 6. * 180.
        })
        .unwrap();
        let mut canvases = app
            .screen()
            .layout_nodes()
            .into_iter()
            .filter(|n| n.kind == nsh_core::ViewKind::Canvas)
            .collect::<Vec<_>>();
        canvases.sort_by(|a, b| a.bounds.origin.y.0.total_cmp(&b.bounds.origin.y.0));
        // Five built cards fit a chunk, six placeholders fit. The
        // frontier moves on every six-card batch.
        assert_eq!(canvases.len(), 6);
        assert!(
            app.screen().layout_nodes().len() <= 16,
            "unexpected native wrappers: {}",
            app.screen().layout_nodes().len()
        );
        for n in &canvases {
            assert!(n.bounds.size.width.0 > 0.);
            assert!(n.bounds.size.height.0 > 0. && n.bounds.size.height.0 <= 2800.);
        }
        let built = canvases
            .iter()
            .take(batch * 6 / 5)
            .map(|n| (n.id, n.bounds))
            .collect::<Vec<_>>();
        assert!(built.starts_with(&completed));
        completed = built;
    }
    app.press("Add pointer and tall plot").unwrap();
    app.wait_until(
        "one overlay and two tall bands",
        nsh_testing::WAIT,
        |screen| {
            screen
                .layout_nodes()
                .iter()
                .filter(|n| n.kind == nsh_core::ViewKind::Canvas)
                .count()
                == 9
        },
    )
    .unwrap();
    let canvases = app
        .screen()
        .layout_nodes()
        .into_iter()
        .filter(|n| n.kind == nsh_core::ViewKind::Canvas)
        .collect::<Vec<_>>();
    assert_eq!(
        canvases
            .iter()
            .filter(|n| n.bounds == completed[0].1)
            .count(),
        2
    );
    assert!(canvases.iter().all(|n| n.bounds.size.height.0 <= 2800.));
    let bottom = canvases
        .iter()
        .map(|n| n.bounds.origin.y.0 + n.bounds.size.height.0)
        .fold(0., f32::max);
    let last = completed.last().unwrap().1;
    assert_eq!(bottom, last.origin.y.0 + last.size.height.0 + 3200.);
}
