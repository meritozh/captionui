//! Select transform: `transforms/select.md`.

use super::normalize::stocks;
use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "select", 1, e01),
        example("transforms", "select", 2, e02),
        example("transforms", "select", 3, e03),
    ]
}

/// `Plot.text(aapl, Plot.selectLast({x: "Date", y: "Close", text: "Close", frameAnchor: "bottom", dy: -6}))`
fn e01() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(Rule::y(0.))
        .layer(Line::cols(data::aapl(), "Date", "Close"))
        .layer(
            Text::cols(data::aapl(), "Date", "Close", "Close")
                .frame_anchor(FrameAnchor::Bottom)
                .dy(-6.)
                .transform(Select::last()),
        )
}

/// The lowest and highest closes, `Plot.selectMinY` and `Plot.selectMaxY`.
fn e02() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(Rule::y(0.))
        .layer(Line::cols(data::aapl(), "Date", "Close"))
        .layer(
            Text::cols(data::aapl(), "Date", "Close", "Close")
                .frame_anchor(FrameAnchor::Top)
                .dy(6.)
                .transform(Select::min_y()),
        )
        .layer(
            Text::cols(data::aapl(), "Date", "Close", "Close")
                .frame_anchor(FrameAnchor::Bottom)
                .dy(-6.)
                .transform(Select::max_y()),
        )
}

/// `Plot.text(stocks, Plot.selectLast({x: "Date", y: "Close", z: "Symbol", text: "Symbol", textAnchor: "start", dx: 3}))`
fn e03() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(Rule::y(0.))
        .layer(Line::cols(stocks(), "Date", "Close").stroke_col("Symbol"))
        .layer(
            Text::cols(stocks(), "Date", "Close", "Symbol")
                .series_col("Symbol")
                .anchor(TextAnchor::Start)
                .dx(3.)
                .transform(Select::last().by("Symbol")),
        )
}
