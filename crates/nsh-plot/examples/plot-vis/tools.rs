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

/// Only these scale demos intentionally show axes with no data marks.
fn axis_only(id: &str) -> bool {
    matches!(
        id.strip_prefix("features-scales-"),
        Some(
            "04" | "05"
                | "06"
                | "07"
                | "08"
                | "09"
                | "10"
                | "11"
                | "12"
                | "13"
                | "14"
                | "15"
                | "16"
                | "17"
                | "21"
                | "31"
        )
    )
}

fn check_images(mark: &nsh_plot::MarkAudit, background: Option<u32>, failures: &mut Vec<String>) {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let mut first = None;
    let mut distinct = false;
    for uri in &mark.images {
        if !uri.starts_with("data:") {
            continue;
        }
        let Some(bytes) = uri
            .split_once(',')
            .filter(|(header, _)| header.ends_with(";base64"))
            .and_then(|(_, data)| STANDARD.decode(data).ok())
        else {
            failures.push("invalid data URI".into());
            continue;
        };
        match image::load_from_memory(&bytes) {
            Ok(img) => {
                let rgba = img.into_rgba8();
                let mut pixels = rgba.pixels().filter(|p| p[3] > 0).peekable();
                if pixels.peek().is_none() {
                    failures.push("fully transparent image".into());
                } else if background
                    .is_some_and(|bg| pixels.all(|p| u32::from_be_bytes(p.0) >> 8 == bg))
                {
                    failures.push("image matches page background".into());
                }
            }
            Err(err) => failures.push(format!("image decode failed: {err}")),
        }
        if let Some(ref original) = first {
            distinct |= original != &bytes
        } else {
            first = Some(bytes)
        }
    }
    // All gallery image marks bind a different portrait for each president.
    if mark.kind == "image" && mark.rows > 1 && !distinct {
        failures.push("missing distinct portraits".into())
    }
}

fn check_plot(example: &Example, dark: bool) -> Vec<String> {
    let id = example.id();
    let theme = PlotTheme::from_theme(&nsh_base::Theme::default(), dark);
    let plot = (example.build)().retained();
    let h = plot.natural_height(WIDTH);
    assert!(h.is_finite() && h > 0.);
    let marks = plot.mark_audit(Size::new(px(WIDTH), px(h)), &theme, 2.);
    let mut failures = Vec::new();
    let mut data = false;
    // Furniture demos must paint their actual subject, even for zero-row generators.
    let subject = match id.as_str() {
        "marks-axis-10" | "marks-axis-11" | "marks-axis-12" | "marks-axis-13" | "marks-axis-15" => {
            Some("axisX")
        }
        "marks-axis-16" => Some("axisY"),
        "marks-frame-01" | "marks-frame-03" | "marks-frame-06" => Some("frame"),
        "marks-grid-02" | "marks-grid-03" | "marks-grid-04" => Some("gridX"),
        _ => None,
    };
    let background = dark.then(|| nsh_core::Color::from(theme.background).0 >> 8);
    for m in &marks {
        let mut reasons = Vec::new();
        if m.nonfinite > 0 {
            reasons.push(format!("{} nonfinite", m.nonfinite))
        }
        check_images(m, background, &mut reasons);
        // Empty facet intersections have no rows. Pointer and crosshair marks
        // are drawn by the overlay and exercised separately by the sweep.
        if m.populated && !m.hover {
            let generator = matches!(m.kind, "raster" | "contour" | "hexgrid");
            // Singleton box plots have coincident quartiles and whiskers.
            // The three diagonal arrows connect a node to itself.
            let degenerate = m.rows == 1
                && matches!(
                    (id.as_str(), m.cell, m.index, m.kind),
                    ("features-facets-03", 0 | 10, 0, "ruleY")
                        | ("features-facets-03", 0 | 10, 1, "barX")
                        | ("marks-box-05", 9 | 10, 1, "ruleX")
                        | ("marks-box-05", 9 | 10, 2, "barY")
                        | ("marks-arrow-02", 0, 1 | 5 | 9, "arrow")
                );
            // A horizon band entirely below the zero baseline is clipped away.
            let below = id == "marks-area-16"
                && m.kind == "areaY"
                && m.index > 0
                && m.visible_paints == 1
                && m.max_y.is_some_and(|y| y <= 0.);
            // Guard against accidental empty-dataset / zero-row regressions
            // (e.g. D10 empty earthquakes or D14 m=0) on populated data marks.
            let expected_empty = !m.furniture
                && !generator
                && m.rows == 0
                && matches!(
                    (id.as_str(), m.kind),
                    // Outlier dots when a facet/box has no outliers beyond whiskers.
                    ("features-shorthand-11", "dot")
                        | ("features-facets-03", "dot")
                        | ("features-facets-04", "dot")
                        | ("features-facets-05", "dot")
                        | ("marks-auto-14", "dot")
                        | ("marks-axis-14", "dot")
                        | ("marks-box-05", "dot")
                        // Filtered subset empty in specific facet cells.
                        | ("features-facets-06", "areaY" | "text")
                        | ("features-facets-07", "text")
                );
            if !m.furniture && !generator && m.rows == 0 && !expected_empty {
                reasons.push("unexpected zero-row data mark".into())
            }
            if (m.rows > 0 || generator) && m.in_canvas_paints == 0 && !degenerate && !below {
                reasons.push("no visible paint in canvas".into())
            }
            if !m.furniture && m.in_canvas_paints > 0 {
                data = true;
                // Background halos and cutouts can accompany foreground ink.
                if dark
                    && m.contrasting_paints == 0
                    && !(id == "transforms-dodge-09" && m.kind == "textX")
                {
                    reasons.push("only page background color".into())
                }
            }
        }
        if !reasons.is_empty() {
            failures.push(format!(
                "cell {} mark {} {} rows={} visible={} inside={} | {}",
                m.cell,
                m.index,
                m.kind,
                m.rows,
                m.visible_paints,
                m.in_canvas_paints,
                reasons.join(", ")
            ))
        }
    }
    if let Some(kind) = subject {
        if !marks
            .iter()
            .any(|m| m.kind == kind && m.in_canvas_paints > 0)
        {
            failures.push(format!("missing visible {kind}"));
        }
    } else if !data && !axis_only(&id) {
        failures.push("no visible data mark".into())
    }
    if id == "marks-axis-13"
        && !(marks
            .iter()
            .any(|m| m.kind == "frame" && m.contrasting_paints > 0)
            && marks
                .iter()
                .any(|m| m.kind == "axisX" && m.outlined_text > 0 && m.white_paints > 0))
    {
        failures.push("missing axis background, ticks or text halo".into());
    }
    if dark {
        let target = match id.as_str() {
            "marks-tree-01" | "marks-tree-02" | "marks-tree-03" | "marks-link-02" => Some("text"),
            "marks-arrow-01" => Some("text"),
            "marks-axis-04" => Some("axisY"),
            "transforms-dodge-09" => Some("textX"),
            _ => None,
        };
        if let Some(kind) = target {
            let mut found = false;
            for m in marks
                .iter()
                .filter(|m| m.kind == kind && m.in_canvas_paints > 0)
            {
                found = true;
                if m.background_paints == 0 || m.white_paints > 0 {
                    failures.push(format!(
                        "wrong dark background paint on {kind} mark {}",
                        m.index
                    ));
                }
            }
            if !found {
                failures.push(format!("missing themed {kind}"));
            }
        }
    }
    if id == "marks-area-16"
        && marks
            .iter()
            .filter(|m| m.kind == "areaY" && m.in_canvas_paints == 0)
            .count()
            != 45
    {
        failures.push("unexpected number of empty horizon bands".into());
    }
    if matches!(
        id.as_str(),
        "transforms-dodge-08" | "transforms-dodge-09" | "transforms-dodge-10"
    ) {
        // Observable Plot's docs render at 688px width; at the gallery's 640px
        // width, the tallest beeswarm column slightly clips a few top items
        // above y=0 while preserving the docs' exact spec radii (r=3 / 30px cap).
        let (expected, max_clipped) = if id.ends_with("08") {
            (180., 12usize)
        } else {
            (790., 25usize)
        };
        if h != expected
            || marks.iter().any(|m| {
                !m.furniture
                    && (m.in_canvas_paints == 0
                        || m.visible_paints.saturating_sub(m.in_canvas_paints) > max_clipped)
            })
        {
            failures.push(format!(
                "dodge marks exceed expected {expected}px height or 640px top-pile clip bound (<= {max_clipped})"
            ));
        }
    }
    if id == "features-plots-06" {
        let origins = marks
            .iter()
            .filter(|m| m.kind == "frame")
            .map(|m| m.first_origin)
            .collect::<Vec<_>>();
        if origins != [Some((0., 0.)), Some((40., 20.))] {
            failures.push(format!(
                "incorrect outer/inner frame positions: {origins:?}"
            ));
        }
    }
    // Counts alone cannot detect coincident bars, displaced labels, or
    // an empty earthquake dataset over a perfectly visible map.
    match id.as_str() {
        "features-plots-05" => {
            let bars: Vec<_> = marks
                .iter()
                .filter(|m| m.kind == "barY")
                .filter_map(|m| m.first_origin)
                .collect();
            if !matches!(bars.as_slice(),[(x,y),(u,v)] if (x-u-4.).abs()<0.001 && (y-v-4.).abs()<0.001)
            {
                failures.push(format!("expected 4px bar offsets, got {bars:?}"))
            }
        }
        "marks-axis-04" | "marks-axis-06" => {
            let expected = if id.ends_with("04") { 9. } else { 35. };
            let tick = marks
                .iter()
                .find(|m| m.kind == "axisY")
                .and_then(|m| m.first_text);
            if tick.is_none_or(|(x, _)| x != expected) {
                failures.push(format!("expected axisY label x={expected}, got {tick:?}"))
            }
        }
        "features-projections-01"
            if !marks
                .iter()
                .any(|m| m.kind == "dot" && m.rows > 0 && m.in_canvas_paints > 0) =>
        {
            failures.push("missing earthquake dots".into())
        }
        _ => {}
    }
    failures
}

pub(super) fn audit_gallery(filter: Option<&str>) -> Result<usize, String> {
    let all = examples::examples();
    let mut failures = Vec::new();
    if filter.is_none() && all.len() != 451 {
        failures.push(format!("expected 451 examples, got {}", all.len()))
    }
    let mut count = 0;
    for example in all
        .iter()
        .filter(|e| filter.is_none_or(|f| f.split(',').any(|part| e.id().contains(part))))
    {
        for (dark, name) in [(false, "Light"), (true, "Dark")] {
            count += 1;
            let errors = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                check_plot(example, dark)
            }))
            .unwrap_or_else(|_| vec!["panic".to_owned()]);
            for error in errors {
                failures.push(format!("{:<34} | {name:<5} | {error}", example.id()))
            }
        }
    }
    if count == 0 {
        return Err("no examples match".into());
    }
    if failures.is_empty() {
        Ok(count)
    } else {
        Err(format!(
            "{} failures in {count} drawings\n{:<34} | theme | mark / reason\n{}",
            failures.len(),
            "example",
            failures.join("\n")
        ))
    }
}

/// Optional env: SNAPSHOT_FILTER=marks-dot
pub fn snapshots() {
    match audit_gallery(std::env::var("SNAPSHOT_FILTER").ok().as_deref()) {
        Ok(n) => println!("{n} Light/Dark drawings passed per-mark checks"),
        Err(table) => {
            eprintln!("{table}");
            std::process::exit(1)
        }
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
            let h = plot.natural_height(WIDTH);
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
        .unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/plot-vis/snapshots")
        });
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
