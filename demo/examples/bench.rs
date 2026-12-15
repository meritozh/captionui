//! Time what the docs view pays per example: building the plot, running its
//! pipeline (`natural_height`), and recording its NSH Canvas drawing.
//!
//! `cargo run --release -p nsh-plot-demo --example bench` prints the slowest
//! examples and the total per page; `BENCH_FILTER=marks-dot` narrows it.

use std::time::Instant;

use nsh_core::prelude::{Size, px};
use nsh_plot::PlotTheme;
use nsh_plot_demo::examples;

fn main() {
    let filter = std::env::var("BENCH_FILTER").ok();
    let all = examples::examples();
    let theme = PlotTheme::default();
    // Warm dataset caches.
    for example in &all {
        let _ = (example.build)();
    }
    let mut timings: Vec<(String, String, f64, f64, f64)> = Vec::new();
    for example in &all {
        let id = example.id();
        if filter.as_ref().is_some_and(|f| !id.contains(f.as_str())) {
            continue;
        }
        let runs: usize = std::env::var("BENCH_RUNS")
            .ok()
            .and_then(|r| r.parse().ok())
            .unwrap_or(3);
        let start = Instant::now();
        for _ in 0..runs {
            let _ = (example.build)();
        }
        let build = start.elapsed().as_secs_f64() * 1e3 / runs as f64;
        let plot = (example.build)();
        let start = Instant::now();
        let mut h = 400.0;
        for _ in 0..runs {
            h = plot.natural_height(640.);
        }
        let pipeline = start.elapsed().as_secs_f64() * 1e3 / runs as f64;
        let mut paint_plot = (example.build)();
        let start = Instant::now();
        for _ in 0..runs {
            let _ = paint_plot.render_drawing(Size::new(px(640.0), px(h)), &theme, 2.0);
        }
        let paint = start.elapsed().as_secs_f64() * 1e3 / runs as f64;
        timings.push((
            id.to_string(),
            format!("{}/{}", example.section, example.page),
            build,
            pipeline,
            paint,
        ));
    }
    timings.sort_by(|a, b| (b.2 + b.3 + b.4).total_cmp(&(a.2 + a.3 + a.4)));
    println!("slowest examples (ms: build, pipeline, canvas record):");
    for (id, _, build, pipeline, paint) in timings.iter().take(20) {
        println!("  {id:32} {build:8.2} {pipeline:8.2} {paint:8.2}");
    }
    let total: f64 = timings.iter().map(|t| t.2 + t.3 + t.4).sum();
    println!("all {} examples: {total:.1} ms", timings.len());
}