//! Markers: `features/markers.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![example("features", "markers", 1, e01)]
}

/// The page's marker control starts at `circle`.
fn e01() -> Plot {
    Plot::new().rule_y(0.).layer(
        Line::y_cols(data::crimea(), "date", "deaths")
            .stroke_col("cause")
            .marker(Marker::CircleFill),
    )
}
