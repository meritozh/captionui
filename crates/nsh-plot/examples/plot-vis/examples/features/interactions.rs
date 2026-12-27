//! Interactions: `features/interactions.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("features", "interactions", 1, e01),
        example("features", "interactions", 2, e02),
    ]
}

/// `Plot.dot(olympians, {x: "weight", y: "height", stroke: "sex", channels: {name, sport}, tip: true}).plot()`
fn e01() -> Plot {
    Scatter::cols(data::olympians(), "weight", "height")
        .stroke_col("sex")
        .channel_col("name", "name")
        .channel_col("sport", "sport")
        .tip(Tip::auto())
        .into_plot()
}

/// `Plot.plot({marks: [Plot.dot(olympians, ...), Plot.crosshair(olympians, {x: "weight", y: "height"})]})`
fn e02() -> Plot {
    Plot::new()
        .layer(Scatter::cols(data::olympians(), "weight", "height").stroke_col("sex"))
        .layer(Crosshair::xy_cols(data::olympians(), "weight", "height"))
}