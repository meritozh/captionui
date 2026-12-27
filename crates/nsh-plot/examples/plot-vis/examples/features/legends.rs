//! Legends: `features/legends.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("features", "legends", 1, e01),
        example("features", "legends", 2, e02),
        example("features", "legends", 3, e03),
    ]
}

fn e01() -> Plot {
    Plot::new()
        .color_scale(ColorScale::new().legend(true))
        .layer(Scatter::cols(data::olympians(), "weight", "height").stroke_col("sex"))
}

fn e02() -> Plot {
    Plot::new()
        .color_scale(ColorScale::sequential(Scheme::BuRd).legend(true))
        .rule_y(0.)
        .layer(Scatter::cols(data::gistemp(), "Date", "Anomaly").stroke_col("Anomaly"))
}

fn e03() -> Plot {
    Plot::new()
        .grid(true)
        .x_axis(Axis::new().label("Body mass (g)"))
        .y_axis(Axis::new().label("Flipper length (mm)"))
        .symbol_scale(SymbolScale::new().legend(true))
        .layer(
            Scatter::cols(data::penguins(), "body_mass_g", "flipper_length_mm")
                .stroke_col("species")
                .symbol_col("species"),
        )
}
