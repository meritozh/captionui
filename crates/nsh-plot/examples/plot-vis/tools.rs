//! CLI verification and benchmark subcommands for `plot-vis`.
//!
//! Run any subcommand via:
//! ```sh
//! cargo run --release -p nsh-plot --example plot-vis -- <subcommand>
//! ```

use std::path::PathBuf;
use std::time::Instant;

use nsh_core::prelude::{Bounds, Size, point, px, size};
use nsh_plot::{PlotTheme, RetainedPlot};

use crate::examples::{self, Example};

const WIDTH: f32 = 640.;
const COMPARE_GRID: u32 = 48;

/// Verifies every ported documentation example records a non-empty NSH
/// Canvas drawing and summarizes op counts per chart.
///
/// Optional env: `SNAPSHOT_FILTER=marks-dot`.
pub fn snapshots() {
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

/// Time what the docs view pays per example: building the plot, running its
/// pipeline (`natural_height`), and recording its NSH Canvas drawing.
///
/// Optional env: `BENCH_FILTER=marks-dot`, `BENCH_RUNS=3`.
pub fn bench() {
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
            h = plot.natural_height(WIDTH);
        }
        let pipeline = start.elapsed().as_secs_f64() * 1e3 / runs as f64;
        let mut paint_plot = (example.build)();
        let start = Instant::now();
        for _ in 0..runs {
            let _ = paint_plot.render_drawing(Size::new(px(WIDTH), px(h)), &theme, 2.0);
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

/// Benchmark interactive hover latency on NSH's layered `RetainedPlot` vs
/// re-resolving and re-recording every frame.
///
/// Optional env: `BENCH_PAGE=transforms/group`.
pub fn frame_bench() {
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
            let h = p.natural_height(WIDTH);
            let _ = p.render_drawing(Size::new(px(WIDTH), px(h)), &theme, 2.0);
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
            let h = p.natural_height(WIDTH);
            let _ = p.cached_drawing(Size::new(px(WIDTH), px(h)), &theme, 2.0);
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
            let _ = p.cached_drawing(Size::new(px(WIDTH), px(*h)), &theme, 2.0);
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

/// Dumps what the pipeline resolves for every ported documentation example
/// to `$DUMP_DIR/<id>.txt`: the identity harness for pipeline rewrites.
///
/// Required env: `DUMP_DIR=/tmp/dump`. Optional env: `DUMP_FILTER=marks-dot,transforms-bin`.
pub fn dump() {
    let dir = PathBuf::from(std::env::var("DUMP_DIR").expect("set DUMP_DIR to the output folder"));
    std::fs::create_dir_all(&dir).expect("failed to create the dump directory");
    let filter = std::env::var("DUMP_FILTER").ok();
    let all = examples::examples();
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

    let mut panicked = Vec::new();
    for example in &selected {
        let id = example.id();
        let dumped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let plot = (example.build)();
            let mut dump = plot.debug_dump(WIDTH);
            let height = plot.natural_height(WIDTH);
            let bounds = Bounds::new(point(px(0.), px(0.)), size(px(WIDTH), px(height)));
            dump.push_str("--- frame\n");
            dump.push_str(&plot.debug_dump_frame(bounds));
            dump
        }));
        let dump = dumped.unwrap_or_else(|_| {
            panicked.push(id.to_string());
            "panicked\n".to_string()
        });
        let path = dir.join(format!("{id}.txt"));
        std::fs::write(&path, dump)
            .unwrap_or_else(|error| panic!("failed to write {}: {error}", path.display()));
    }
    println!(
        "dumped {} examples to {}{}",
        selected.len(),
        dir.display(),
        if panicked.is_empty() {
            String::new()
        } else {
            format!(", {} panicked: {}", panicked.len(), panicked.join(" "))
        }
    );
}

/// Verify Observable Plot pointer / crosshair / tip hit-testing on interactive examples.
///
/// Optional env: `HOVER_EXAMPLE=interactions-crosshair`.
pub fn hover_capture() {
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
            let h = plot.natural_height(WIDTH).clamp(60.0, 2400.0);
            let _ = plot.cached_drawing(Size::new(px(WIDTH), px(h)), &theme, 2.0);
            let mut matched = 0usize;
            let mut max_ops = 0usize;
            for r in 0..8 {
                for c in 0..10 {
                    let x = 40.0 + c as f32 * 56.0;
                    let y = 20.0 + r as f32 * ((h - 40.0).max(10.0) / 8.0);
                    let m = plot.pointer_hit_test(point(px(x), px(y)));
                    if !m.is_empty() {
                        matched += 1;
                        let ops = plot
                            .paint_pointer_matches(&m, &theme, 2.0)
                            .finish()
                            .ops
                            .len();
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

fn ink(path: &std::path::Path, trim: bool) -> Option<Vec<f32>> {
    let image = image::open(path).ok()?.to_luma8();
    let (w, h) = image.dimensions();
    // Trim the white border so both renders frame the chart alike.
    let mut bounds = (w, h, 0, 0);
    for (x, y, p) in image.enumerate_pixels() {
        if p.0[0] < 235 {
            bounds = (
                bounds.0.min(x),
                bounds.1.min(y),
                bounds.2.max(x),
                bounds.3.max(y),
            );
        }
    }
    if !trim || bounds.2 <= bounds.0 || bounds.3 <= bounds.1 {
        bounds = (0, 0, w - 1, h - 1);
    }
    let (x0, y0, x1, y1) = bounds;
    let crop = image::imageops::crop_imm(&image, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image();
    let small = image::imageops::resize(
        &crop,
        COMPARE_GRID,
        COMPARE_GRID,
        image::imageops::FilterType::Triangle,
    );
    Some(small.pixels().map(|p| 1. - p.0[0] as f32 / 255.).collect())
}

/// Score each snapshot against Plot's reference render using ink-grid correlation.
///
/// Required env: `REFERENCE_DIR=/path/to/ref`.
/// Optional env: `SNAPSHOTS_DIR=/path/to/snapshots` (defaults to `examples/plot-vis/snapshots`).
pub fn compare() {
    let reference = PathBuf::from(std::env::var("REFERENCE_DIR").expect("REFERENCE_DIR"));
    let ours_dir = std::env::var("SNAPSHOTS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/plot-vis/snapshots"));
    let mut scores = Vec::new();
    for entry in std::fs::read_dir(&ours_dir).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let (Some(a), Some(b)) = (ink(&entry.path(), true), ink(&reference.join(&name), true))
        else {
            continue;
        };
        let n = a.len() as f32;
        let (ma, mb) = (a.iter().sum::<f32>() / n, b.iter().sum::<f32>() / n);
        let (mut num, mut da, mut db) = (0., 0., 0.);
        for (x, y) in a.iter().zip(&b) {
            num += (x - ma) * (y - mb);
            da += (x - ma).powi(2);
            db += (y - mb).powi(2);
        }
        let r = if da > 0. && db > 0. {
            num / (da * db).sqrt()
        } else {
            0.
        };
        scores.push((r, name.trim_end_matches(".png").to_string()));
    }
    scores.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (r, name) in &scores {
        println!("{r:.3} {name}");
    }
    let mean = scores.iter().map(|s| s.0).sum::<f32>() / scores.len().max(1) as f32;
    eprintln!("{} compared, mean {mean:.3}", scores.len());
}
