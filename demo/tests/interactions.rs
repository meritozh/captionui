//! Headless interaction, Observable Plot parity, and gallery UI tests:
//!
//! 1. Verifies all 451 ported examples record non-empty NSH Canvas drawings.
//! 2. Verifies exact Observable Plot interactive parity:
//!    - Static charts have `interactive() == false` (no unwanted crosshair/tooltip).
//!    - Interactive charts (`crosshair*`, `pointer*`, `tip: true`) produce
//!      non-empty pointer matches and non-empty overlay drawings when swept.
//! 3. Verifies the NSH gallery sidebar & headings contain zero raw MDX tags
//!    (`<VersionBadge .../>`) or markdown anchors (`{#...}`).

use nsh_core::prelude::{Size, point, px};
use nsh_plot::PlotTheme;
use nsh_plot_demo::examples;

#[test]
fn sweeping_every_example_matches_observable_plot_interactivity() {
    let all = examples::examples();
    let theme = PlotTheme::default();
    let mut failures = Vec::new();
    let mut interactive_total = 0usize;
    let mut static_total = 0usize;

    for example in &all {
        let id = example.id();
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let plot = (example.build)().retained();
            let height = plot.natural_height(640.0).clamp(60.0, 2400.0);
            let drawing = plot.cached_drawing(Size::new(px(640.0), px(height)), &theme, 2.0);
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
                            let overlay = plot.paint_pointer_matches(&matches, &theme, 2.0).finish();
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
    let config = nsh_engine::EngineConfig::new(
        nsh_plot_demo::app_root().expect("app_root should initialize"),
    );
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
    app.press("Marks").expect("press Marks section header to expand");
    app.wait_for("Bar mark").expect("Bar mark should appear after expanding Marks");
    app.press("Marks").expect("press Marks section header to collapse");
    app.wait_for_gone("Bar mark", nsh_testing::WAIT).expect("Bar mark should hide after collapsing Marks");
}