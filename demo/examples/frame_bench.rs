//! Benchmark interactive hover latency on NSH's layered RetainedPlot vs
//! re-resolving and re-recording every frame.
//!
//! ```sh
//! BENCH_PAGE=transforms/group cargo run --release -p nsh-plot-demo --example frame_bench
//! ```

use std::time::Instant;

use nsh_core::prelude::{Size, point, px};
use nsh_plot::{PlotTheme, RetainedPlot};
use nsh_plot_demo::examples::{self, Example};

fn main() {
    let page = std::env::var("BENCH_PAGE").unwrap_or_else(|_| "transforms/group".into());
    let (section, name) = page.split_once('/').expect("BENCH_PAGE is section/page");
    let moves = 60usize;
    let theme = PlotTheme::default();

    let page_examples: Vec<Example> = examples::examples()
        .into_iter()
        .filter(|e| e.section == section && e.page == name)
        .collect();
    let n = page_examples.len();
    assert!(n > 0, "no examples on page {page}");

    // 1. Fresh rebuild + re-record every frame.
    let start = Instant::now();
    let mut fresh_total = 0.0;
    let mut fresh_worst = 0.0_f64;
    for _ in 0..5 {
        let t0 = Instant::now();
        for ex in &page_examples {
            let mut p = (ex.build)();
            let h = p.natural_height(640.0);
            let _ = p.render_drawing(Size::new(px(640.0), px(h)), &theme, 2.0);
        }
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        fresh_total += ms;
        fresh_worst = fresh_worst.max(ms);
    }
    let fresh_first = start.elapsed().as_secs_f64() * 1e3 / 5.0;

    // 2. RetainedPlot (memoized static canvas + O(N) hover hit-test only).
    let t0 = Instant::now();
    let retained: Vec<(RetainedPlot, f32)> = page_examples
        .iter()
        .map(|ex| {
            let p = (ex.build)().retained();
            let h = p.natural_height(640.0);
            let _ = p.cached_drawing(Size::new(px(640.0), px(h)), &theme, 2.0);
            (p, h)
        })
        .collect();
    let build_ms = t0.elapsed().as_secs_f64() * 1e3;

    let mut hover_total = 0.0;
    let mut hover_worst = 0.0_f64;
    let mut hits = 0usize;
    for i in 0..moves {
        let x = 60.0 + (i * 37 % 540) as f32;
        let t0 = Instant::now();
        for (p, h) in &retained {
            // Static canvas lookup is O(1) cache hit; only hit_test runs on hover.
            let _ = p.cached_drawing(Size::new(px(640.0), px(*h)), &theme, 2.0);
            let y = 20.0 + ((i * 53) as f32 % (*h - 40.0).max(20.0));
            if p.hit_test(point(px(x), px(y))).is_some() {
                hits += 1;
            }
        }
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        hover_total += ms;
        hover_worst = hover_worst.max(ms);
    }

    println!("{page} ({n} charts):");
    println!(
        "  rebuilt every frame: mean {:7.2} ms, worst {:7.2} ms",
        fresh_total / 5.0,
        fresh_worst
    );
    println!(
        "  retained + layered:  initial build {:7.2} ms, pointer move mean {:7.3} ms, worst {:7.3} ms ({hits} hits)",
        build_ms,
        hover_total / moves as f64,
        hover_worst
    );
    let _ = fresh_first;
}