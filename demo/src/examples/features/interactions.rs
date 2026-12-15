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
    dot(data::olympians())
        .x("weight")
        .y("height")
        .stroke("sex")
        .channel("name", "name")
        .channel("sport", "sport")
        .tip(true)
        .plot()
}

/// `Plot.plot({marks: [Plot.dot(olympians, ...), Plot.crosshair(olympians, {x: "weight", y: "height"})]})`
fn e02() -> Plot {
    Plot::plot()
        .mark(
            dot(data::olympians())
                .x("weight")
                .y("height")
                .stroke("sex"),
        )
        .mark(crosshair(data::olympians()).x("weight").y("height"))
}