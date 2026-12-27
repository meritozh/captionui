//! Linear regression mark: `marks/linear-regression.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "linear-regression", 1, e01),
        example("marks", "linear-regression", 2, e02),
        example("marks", "linear-regression", 3, e03),
        example("marks", "linear-regression", 4, e04),
    ]
}

fn e01() -> Plot {
    Plot::new()
        .layer(Scatter::cols(data::cars(), "weight (lb)", "power (hp)"))
        .layer(
            LinearRegression::y_cols(data::cars(), "weight (lb)", "power (hp)")
                .stroke(Color::red()),
        )
}

/// Start the static example partway through the slider so the fit is visible.
fn e02() -> Plot {
    let m = 50;
    let first: Dataset = data::cars().rows().iter().take(m).cloned().collect();
    Plot::new()
        .layer(
            Scatter::cols(data::cars(), "weight (lb)", "power (hp)")
                .fill(Color::Current)
                .fill_opacity(0.2),
        )
        .layer(Scatter::cols(first.clone(), "weight (lb)", "power (hp)"))
        .layer(
            LinearRegression::y_cols(first, "weight (lb)", "power (hp)").stroke(Color::red()),
        )
}

fn e03() -> Plot {
    Plot::new()
        .grid(true)
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .fill_col("species"),
        )
        .layer(
            LinearRegression::y_cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .stroke_col("species"),
        )
        .layer(LinearRegression::y_cols(
            data::penguins(),
            "culmen_length_mm",
            "culmen_depth_mm",
        ))
}

fn e04() -> Plot {
    Plot::new()
        .layer(
            Scatter::cols(data::cars(), "weight (lb)", "power (hp)")
                .stroke_opacity(0.5)
                .radius(2.),
        )
        .layer(
            LinearRegression::y_cols(data::cars(), "weight (lb)", "power (hp)")
                .stroke(Color::steel_blue()),
        )
        .layer(
            LinearRegression::x_cols(data::cars(), "weight (lb)", "power (hp)")
                .stroke(Color::orange()),
        )
}
