//! Transforms: `features/transforms.md`.

use crate::prelude::*;
use nsh_plot::transform::BinEdges;

pub fn examples() -> Vec<Example> {
    vec![
        Example {
            height: 820.,
            ..example("features", "transforms", 1, e01)
        },
        Example {
            height: 860.,
            ..example("features", "transforms", 2, e02)
        },
        example("features", "transforms", 3, e03),
        example("features", "transforms", 4, e04),
        example("features", "transforms", 5, e05),
        example("features", "transforms", 6, e06),
    ]
}

fn e01() -> Plot {
    Plot::new()
        .margin_left(120.)
        .x_axis(
            Axis::new()
                .label("Vehicles per hour (thousands)")
                .transform(|x| x / 1000.),
        )
        .y_axis(Axis::new().no_label())
        .rule_x(0.)
        .layer(Tick::x_cols(data::traffic(), "vehicles", "location").stroke_opacity(0.3))
        .layer(
            Tick::x_cols(data::traffic(), "vehicles", "location")
                .stroke(Color::red())
                .stroke_width(4.)
                .transform(Group::y().x_out(Reduce::Median))
                .sort_domain(SortDomain::y().by_x().asc()),
        )
}

fn e02() -> Plot {
    Plot::new()
        .margin_left(120.)
        .padding(0.)
        .y_axis(Axis::new().no_label())
        .color_scale(
            ColorScale::sequential(Scheme::YlGnBu)
                .legend(true)
                .zero(true),
        )
        .layer(
            Cell::from_data(data::traffic())
                .x_by(|d| {
                    d.date("date")
                        .map(|date| Value::Number(chrono::Timelike::hour(&date) as f64))
                        .unwrap_or(Value::Null)
                })
                .y_col("location")
                .fill_col("vehicles")
                .inset(0.5)
                .transform(Group::xy().fill(Reduce::Median))
                .sort_domain(SortDomain::y().by_fill().asc()),
        )
}

/// `d3.bin().thresholds(80).value((d) => d.weight)(olympians)`: each bin's
/// bounds `x0`, `x1` and its `length`.
fn bins() -> Dataset {
    let olympians = data::olympians();
    let weights: Vec<f64> = olympians
        .rows()
        .iter()
        .filter_map(|d| d.number("weight"))
        .collect();
    let Some(edges) = BinEdges::of(&weights, Thresholds::Count(80)) else {
        return Dataset::new([]);
    };
    let mut lengths = vec![0usize; edges.count];
    for &weight in &weights {
        lengths[edges.slot(weight)] += 1;
    }
    Dataset::new(lengths.into_iter().enumerate().map(|(i, length)| {
        let (x0, x1) = edges.bounds(i);
        Row::empty()
            .with("x0", Value::Number(x0))
            .with("x1", Value::Number(x1))
            .with("length", Value::Number(length as f64))
    }))
}

/// `Plot.rectY(bins, {x1: "x0", x2: "x1", y2: "length"}).plot()`
fn e03() -> Plot {
    Rect::vertical_data(bins())
        .x1_col("x0")
        .x2_col("x1")
        .y2_col("length")
        .into_plot()
}

fn e04() -> Plot {
    Rect::vertical_col(data::olympians(), "weight")
        .fill_col("sex")
        .transform(Bin::auto().y(Reduce::Count))
        .into_plot()
        .color_scale(ColorScale::new().legend(true))
}

/// The docs blend the overlapping series with `mixBlendMode: "multiply"`.
fn e05() -> Plot {
    Plot::new().y_axis(Axis::new().percent(true)).layer(
        Rect::vertical_col(data::olympians(), "weight")
            .fill_col("sex")
            .blend_mode(BlendMode::Multiply)
            .transform(Bin::auto().y2(Reduce::Count))
            .transform(Normalize::y(NormalizeBasis::Sum)),
    )
}

/// The docs' custom `transform: (data, facets) => …` keeps the Michigan
/// divisions of each facet; a mark takes no custom transform here, and the
/// mark's `filter` does the same job.
fn e06() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true).label("Unemployment (%)"))
        .color_scale(
            ColorScale::new()
                .domain([false, true])
                .colors([Color::hex(0xcccccc), Color::red()]),
        )
        .rule_y(0.)
        .layer(
            Line::cols(data::bls_metro_unemployment(), "date", "unemployment")
                .filter(|d| d.text("division").is_some_and(|d| d.contains(", MI ")))
                .series_col("division"),
        )
}
