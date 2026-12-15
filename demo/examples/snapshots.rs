//! Verifies every ported documentation example records a non-empty NSH
//! Canvas drawing and summarizes op counts per chart.
//!
//! ```sh
//! cargo run -p nsh-plot-demo --example snapshots
//! SNAPSHOT_FILTER=marks-dot cargo run -p nsh-plot-demo --example snapshots
//! ```

use nsh_core::prelude::{Size, px};
use nsh_plot::PlotTheme;
use nsh_plot_demo::examples;

const WIDTH: f32 = 640.;

fn main() {
    let filter = std::env::var("SNAPSHOT_FILTER").ok();
    let all = examples::examples();
    let theme = PlotTheme::default();
    let selected: Vec<_> = all
        .iter()
        .filter(|example| {
            filter
                .as_ref()
                .is_none_or(|filter| filter.split(',').any(|f| example.id().contains(f)))
        })
        .collect();
    if selected.is_empty() {
        println!("no examples match");
        return;
    }

    let mut failures = Vec::new();
    let mut total_ops = 0usize;
    for example in &selected {
        let id = example.id();
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut plot = (example.build)();
            let height = plot.natural_height(WIDTH).clamp(60.0, 2400.0);
            let drawing = plot.render_drawing(Size::new(px(WIDTH), px(height)), &theme, 2.0);
            drawing.ops.len()
        }));
        match res {
            Ok(ops) if ops > 0 => total_ops += ops,
            Ok(_) => failures.push(format!("{id}: zero canvas ops")),
            Err(_) => failures.push(format!("{id}: panicked while recording")),
        }
    }
    println!(
        "recorded {} NSH canvas drawings ({total_ops} total ops, {} failures)",
        selected.len(),
        failures.len()
    );
    if !failures.is_empty() {
        for f in &failures {
            eprintln!("  FAIL: {f}");
        }
        std::process::exit(1);
    }
}