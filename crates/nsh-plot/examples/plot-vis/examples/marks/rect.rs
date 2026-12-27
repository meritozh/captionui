//! Rect mark: `marks/rect.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "rect", 1, e01),
        example("marks", "rect", 2, e02),
        example("marks", "rect", 3, e03),
        example("marks", "rect", 4, e04),
        example("marks", "rect", 5, e05),
        example("marks", "rect", 6, e06),
        Example {
            height: 640.,
            ..example("marks", "rect", 7, e07)
        },
        example("marks", "rect", 8, e08),
        example("marks", "rect", 9, e09),
        example("marks", "rect", 10, e10),
        example("marks", "rect", 11, e11),
        example("marks", "rect", 12, e12),
    ]
}

/// The docs' `bins`: `d3.bin()` of a thousand seeded normal samples, with
/// d3's default Sturges thresholds (nice steps of 0.5).
fn bins() -> Dataset {
    let mut normal = data::random_normal(42);
    let samples: Vec<f64> = (0..1000).map(|_| normal()).collect();
    let step = 0.5;
    let lo = (samples.iter().cloned().fold(f64::INFINITY, f64::min) / step).floor() as i64;
    let hi = (samples.iter().cloned().fold(f64::NEG_INFINITY, f64::max) / step).ceil() as i64;
    Dataset::new((lo..hi).map(|i| {
        let x0 = i as f64 * step;
        let x1 = x0 + step;
        let length = samples.iter().filter(|&&s| s >= x0 && s < x1).count();
        Row::empty()
            .with("x0", x0)
            .with("x1", x1)
            .with("length", length as f64)
    }))
}

fn e01() -> Plot {
    Plot::new().projection("albers-usa").layer(
        Rect::from_data(data::countyboxes())
            .x1_col("0") // or ([x1]) => x1
            .y1_col("1") // or ([, y1]) => y1
            .x2_col("2") // or ([,, x2]) => x2
            .y2_col("3") // or ([,,, y2]) => y2
            .stroke(Color::Current),
    )
}

/// `Plot.rectY(bins, {x1: "x0", x2: "x1", y: "length"}).plot({round: true})`
fn e02() -> Plot {
    Rect::vertical_data(bins())
        .x1_col("x0")
        .x2_col("x1")
        .y_col("length")
        .into_plot()
        .x_axis(Axis::new().round(true))
        .y_axis(Axis::new().round(true))
}

/// `Plot.rectY(d3.range(1000).map(d3.randomNormal()), Plot.binX()).plot()`
fn e03() -> Plot {
    let mut normal = data::random_normal(3);
    let samples: Vec<f64> = (0..1000).map(|_| normal()).collect();
    Rect::vertical_data(Dataset::values_of(samples))
        .transform(Bin::auto().y(Reduce::Count))
        .into_plot()
}

fn e04() -> Plot {
    Plot::new()
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .fill_col("sex")
                .transform(Bin::auto().y(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

fn e05() -> Plot {
    Plot::new()
        .x_axis(Axis::new().round(true))
        .y_axis(Axis::new().round(true))
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .fill_col("sex")
                .blend_mode(BlendMode::Multiply)
                .transform(Bin::auto().y2(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

fn e06() -> Plot {
    Plot::new()
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .facet_y_col("sex")
                .transform(Bin::auto().y(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

fn e07() -> Plot {
    Plot::new()
        .height(640.)
        .margin_left(60.)
        .color_scale(ColorScale::symlog().scheme(Scheme::YlGnBu))
        .layer(
            Rect::from_data(data::diamonds())
                .x_col("carat")
                .y_col("price")
                .transform(Bin::count(100).fill(Reduce::Count)),
        )
}

/// `order: "HeadCount", reverse: true` sorts the rows before stacking them
/// in input order; `insetLeft`/`insetRight: 0.2` are an all-sides
/// `inset(0.2)`.
fn e08() -> Plot {
    // Rows are sorted by HeadCount descending up front and stacked in input order.
    let mut sorted: Vec<Row> = data::povcalnet().rows().to_vec();
    sorted.sort_by(|a, b| b.num("HeadCount").total_cmp(&a.num("HeadCount")));
    Plot::new()
        .x_axis(Axis::new().label("Population (millions)"))
        .y_axis(
            Axis::new()
                .percent(true)
                .label("Proportion living on less than $30 per day (%)"),
        )
        .layer(
            Rect::vertical_col(Dataset::new(sorted), "ReqYearPopulation")
                .filter(|d| {
                    d.text("CoverageType")
                        .is_some_and(|t| t.as_ref() == "N" || t.as_ref() == "A")
                })
                .y2_col("HeadCount") // y2 to avoid stacking by y
                .transform(Stack::x())
                .tip_title(|d| {
                    format!(
                        "{}\n{:.1}%",
                        d.text("CountryName").map_or("", |s| s.as_ref()),
                        d.num("HeadCount") * 100.
                    )
                })
                .inset(0.2),
        )
        .layer(Rule::y(0.))
}

fn e09() -> Plot {
    let year2015: Dataset = data::seattle()
        .rows()
        .iter()
        .filter(|d| d.date("date").is_some_and(|date| date.year() == 2015))
        .cloned()
        .collect();
    Plot::new()
        .aspect_ratio(1.)
        .y_axis(Axis::new().ticks(12).tick_format(|v: &Value| {
            // Plot.formatMonth("en", "narrow")
            // d3's formatMonth wraps month 12 back to January.
            let month = (v.as_number().unwrap_or(0.) as usize) % 12;
            "JFMAMJJASOND"
                .chars()
                .nth(month)
                .map(String::from)
                .unwrap_or_default()
        }))
        .layer(
            Rect::from_data(year2015)
                .x_by(|d| d.date("date").map_or(f64::NAN, |date| date.day() as f64))
                .y_by(|d| d.date("date").map_or(f64::NAN, |date| date.month0() as f64))
                .interval(Interval::Step(1.))
                .fill_col("temp_max")
                .inset(0.5),
        )
}

/// The docs' slider `r` starts at 4.
fn e10() -> Plot {
    let r = 4.;
    Plot::new()
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .corner_radius(r)
                .transform(Bin::count(10).y(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// Per-corner `ry2: 4, ry1: -4` has no counterpart: a uniform corner radius,
/// clipped to the frame.
fn e11() -> Plot {
    Plot::new()
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .fill_col("sex")
                .corner_radius(4.)
                .clip(true)
                .transform(Bin::auto().y(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// Per-corner `rx1y2: 10, rx1y1: -10` has no counterpart: a uniform corner
/// radius, clipped to the frame.
fn e12() -> Plot {
    Plot::new()
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .fill_col("sex")
                .corner_radius(10.)
                .clip(true)
                .transform(Bin::auto().y(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}
