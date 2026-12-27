//! Hexbin transform: `transforms/hexbin.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    (1..=11)
        .map(|i| {
            let f = [e01, e02, e03, e04, e05, e06, e07, e08, e09, e10, e11][i - 1];
            example("transforms", "hexbin", i, f)
        })
        .collect()
}

use GroupReducer::{Count, Min, Mode};

/// `Plot.dot(olympians, Plot.hexbin({fill: "count"}, {x: "weight", y: "height"}))`
fn e01() -> Plot {
    Scatter::cols(data::olympians(), "weight", "height")
        .transform(HexbinTransform::new(20.).fill(Count))
        .into_plot()
        .color_scale(ColorScale::new().scheme(Scheme::YlGnBu))
}

/// `Plot.dot(olympians, Plot.hexbin({r: "count"}, {x: "weight", y: "height", binWidth}))`
fn e02() -> Plot {
    Scatter::cols(data::olympians(), "weight", "height")
        .transform(HexbinTransform::new(20.).r(Count))
        .into_plot()
}

/// `Plot.hexbin({fill: "count", r: "count"}, {x: "weight", y: "height", stroke: "currentColor"})`
fn e03() -> Plot {
    Scatter::cols(data::olympians(), "weight", "height")
        .stroke(Color::Current)
        .transform(HexbinTransform::new(20.).fill(Count).r(Count))
        .into_plot()
        .color_scale(ColorScale::new().scheme(Scheme::YlGnBu))
}

/// `Plot.hexbin({fill: "mode", r: "count"}, {x: "weight", y: "height", fill: "sex"})`
fn e04() -> Plot {
    Scatter::cols(data::olympians(), "weight", "height")
        .fill_col("sex")
        .series_by(|_| Value::Null)
        .transform(HexbinTransform::new(20.).fill(Mode).r(Count))
        .into_plot()
}

/// `Plot.hexbin({stroke: "mode", r: "count"}, {x: "weight", y: "height", z: "sex", stroke: "sex"})`
fn e05() -> Plot {
    Scatter::cols(data::olympians(), "weight", "height")
        .series_col("sex")
        .stroke_col("sex")
        .transform(HexbinTransform::new(20.).stroke(Mode).r(Count))
        .into_plot()
}

/// `Plot.text(olympians, Plot.hexbin({text: "count"}, {x: "weight", y: "height"}))`
fn e06() -> Plot {
    Text::from_data(data::olympians())
        .x_col("weight")
        .y_col("height")
        .transform(HexbinTransform::new(20.).text(Count))
        .into_plot()
}

/// The walmarts by decade opened, hexbinned over Albers.
fn e07() -> Plot {
    Plot::new()
        .projection("albers")
        .radius_scale(NumericScale::new().range(0.0..=16.0))
        .color_scale(
            ColorScale::new()
                .scheme(Scheme::Spectral)
                .label("First year opened")
                .legend(true),
        )
        .layer(Geo::shape(data::statemesh()).stroke_opacity(0.5))
        .layer(Geo::shape(data::nation()))
        .layer(
            Scatter::cols(data::walmarts(), "longitude", "latitude")
                .fill_col("date")
                .transform(HexbinTransform::new(20.).r(Count).fill(Min)),
        )
}

/// `Plot.hexgrid()` under `Plot.dot(olympians, Plot.hexbin({r: "count"}, {…, fill: "currentColor"}))`
fn e08() -> Plot {
    Plot::new().layer(Hexgrid::new()).layer(
        Scatter::cols(data::olympians(), "weight", "height")
            .fill(Color::Current)
            .transform(HexbinTransform::new(20.).r(Count)),
    )
}

/// `Plot.circle(olympians, Plot.hexbin({r: "count"}, {x: "weight", y: "height"}))`
fn e09() -> Plot {
    Scatter::cols(data::olympians(), "weight", "height")
        .symbol(Symbol::Circle)
        .fill(Color::Current)
        .transform(HexbinTransform::new(20.).r(Count))
        .into_plot()
}

/// `{inset: 10}` over e01.
fn e10() -> Plot {
    e01().inset(10.)
}

/// e01 with explicit `Plot.axisX()` and `Plot.axisY()`.
fn e11() -> Plot {
    e01().layer(AxisMark::x()).layer(AxisMark::y())
}
