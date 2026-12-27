//! Map transform: `transforms/map.md`.
//!
//! Gap: the library's `lineY` always draws its rows at their index along x,
//! ignoring an explicit `x` channel, so the ports that give one use `line`,
//! which is what Plot's `lineY` with an `x` draws.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "map", 1, e01),
        example("transforms", "map", 2, e02),
        example("transforms", "map", 3, e03),
    ]
}

/// `Plot.lineY({length: 600}, Plot.mapY("cumsum", {y: d3.randomNormal()}))`
fn e01() -> Plot {
    Plot::new().layer(Rule::y(0.)).layer(
        Line::y_data(data::normal_samples(600, "y", 42))
            // Plot's `y: d3.randomNormal()` is a function, so the axis has
            // no label.
            .y_by(|d| d.num("y"))
            .transform(Map::y(Mapper::Cumsum)),
    )
}

/// Each day's volume quantile, raw and smoothed with `Plot.windowY(30, …)`:
/// `Plot.mapY("quantile", {x: "Date", y: "Volume"})`.
fn e02() -> Plot {
    Plot::new()
        .layer(Rule::y_values([0., 1.]))
        .layer(
            Line::cols(data::aapl(), "Date", "Volume")
                .transform(Map::y(Mapper::Quantile))
                .stroke_opacity(0.2),
        )
        .layer(
            Line::cols(data::aapl(), "Date", "Volume")
                .transform(Map::y(Mapper::Quantile))
                .transform(Window::new(30).mean().anchor(Anchor::Middle)),
        )
}

/// AAPL's closing price with Bollinger bands: `Plot.map({y1: Plot.bollinger({n, k: -k}), y2: Plot.bollinger({n, k})}, …)`,
/// with the docs' default `n` of 20 and `k` of 2.
fn e03() -> Plot {
    let (n, k) = (20usize, 2.);
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(
            Area::vertical_cols(data::aapl(), "Date", "Close")
                .transform(Map::channel("y1", Mapper::bollinger(n, -k)))
                .transform(Map::channel("y2", Mapper::bollinger(n, k)))
                .fill_opacity(0.2),
        )
        .layer(
            Line::cols(data::aapl(), "Date", "Close")
                .transform(Map::channel("y", Mapper::bollinger(n, 0.)))
                .stroke(Color::blue()),
        )
        .layer(Line::cols(data::aapl(), "Date", "Close").stroke_width(1.))
}
