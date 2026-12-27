//! Crosshair mark: `interactions/crosshair.md`.
//!
//! Each example uses Observable Plot's first-class `crosshair` / `crosshair_x`
//! mark: horizontal/vertical rules plus x/y value labels drawn directly atop
//! the axes with a 5px background halo.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("interactions", "crosshair", 1, e01),
        example("interactions", "crosshair", 2, e02),
        example("interactions", "crosshair", 3, e03),
        example("interactions", "crosshair", 4, e04),
    ]
}

fn e01() -> Plot {
    Plot::new()
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .stroke_col("sex"),
        )
        .layer(Crosshair::xy_cols(
            data::penguins(),
            "culmen_length_mm",
            "culmen_depth_mm",
        ))
}

fn e02() -> Plot {
    Plot::new()
        .layer(Line::cols(data::aapl(), "Date", "Close"))
        .layer(Crosshair::x_cols(data::aapl(), "Date", "Close"))
}

fn e03() -> Plot {
    Plot::new()
        .layer(Tick::x_col(data::penguins(), "body_mass_g"))
        .layer(Crosshair::x_col(data::penguins(), "body_mass_g"))
}

fn e04() -> Plot {
    Plot::new()
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .stroke_col("sex"),
        )
        .layer(
            Crosshair::xy_cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .stroke_col("sex")
                .fill_col("sex")
                .opacity(0.5),
        )
}