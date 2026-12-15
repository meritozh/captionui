//! Verify Observable Plot pointer / crosshair / tip hit-testing on interactive
//! examples (`interactions-crosshair-01..04`, `interactions-pointer-01..05`,
//! `features-interactions-01..02`, `marks-tip-01`, etc.).
//!
//! ```sh
//! cargo run -p nsh-plot-demo --example hover_capture
//! ```

use nsh_core::prelude::{Size, point, px};
use nsh_plot::PlotTheme;
use nsh_plot_demo::examples;

fn main() {
    let filter = std::env::var("HOVER_EXAMPLE").ok();
    let theme = PlotTheme::default();
    let all = examples::examples();

    let mut interactive_count = 0usize;
    let mut static_count = 0usize;
    for ex in &all {
        if let Some(f) = &filter
            && !ex.id().contains(f.as_str())
        {
            continue;
        }
        let plot = (ex.build)().retained();
        if plot.has_pointer_marks() {
            interactive_count += 1;
            let h = plot.natural_height(640.0).clamp(60.0, 2400.0);
            let _ = plot.cached_drawing(Size::new(px(640.0), px(h)), &theme, 2.0);
            let mut matched = 0usize;
            let mut max_ops = 0usize;
            for r in 0..8 {
                for c in 0..10 {
                    let x = 40.0 + c as f32 * 56.0;
                    let y = 20.0 + r as f32 * ((h - 40.0).max(10.0) / 8.0);
                    let m = plot.pointer_hit_test(point(px(x), px(y)));
                    if !m.is_empty() {
                        matched += 1;
                        let ops = plot.paint_pointer_matches(&m, &theme, 2.0).finish().ops.len();
                        max_ops = max_ops.max(ops);
                    }
                }
            }
            println!(
                "  interactive {:28} h={:4.0} hits={:2}/80 overlay_ops={}",
                ex.id(),
                h,
                matched,
                max_ops
            );
        } else {
            static_count += 1;
        }
    }
    println!("total: {interactive_count} interactive, {static_count} static");
}