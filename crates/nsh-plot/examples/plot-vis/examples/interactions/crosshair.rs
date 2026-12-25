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
    Plot::plot()
        .mark(
            dot(data::penguins())
                .x("culmen_length_mm")
                .y("culmen_depth_mm")
                .stroke("sex"),
        )
        .mark(
            crosshair(data::penguins())
                .x("culmen_length_mm")
                .y("culmen_depth_mm"),
        )
}

fn e02() -> Plot {
    Plot::plot()
        .mark(line(data::aapl()).x("Date").y("Close"))
        .mark(crosshair_x(data::aapl()).x("Date").y("Close"))
}

fn e03() -> Plot {
    Plot::plot()
        .mark(tick_x(data::penguins()).x("body_mass_g"))
        .mark(crosshair_x(data::penguins()).x("body_mass_g"))
}

fn e04() -> Plot {
    Plot::plot()
        .mark(
            dot(data::penguins())
                .x("culmen_length_mm")
                .y("culmen_depth_mm")
                .stroke("sex"),
        )
        .mark(
            crosshair(data::penguins())
                .x("culmen_length_mm")
                .y("culmen_depth_mm")
                .color("sex")
                .opacity(0.5),
        )
}