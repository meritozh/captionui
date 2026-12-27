//! Tick mark: `marks/tick.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "tick", 1, e01),
        example("marks", "tick", 2, e02),
        example("marks", "tick", 3, e03),
    ]
}

fn e01() -> Plot {
    let (stateage, ages) = data::stateage();
    Plot::new()
        .x_axis(Axis::new().grid(true).label("Population (%)").percent(true))
        .y_axis(
            Axis::new()
                .domain(ages) // in age order
                .reverse(true)
                .label("Age (years)")
                .label_anchor(LabelAnchor::End),
        )
        .layer(Rule::x(0.))
        .layer(
            Tick::x_cols(stateage, "population", "age")
                .series_col("state")
                .transform(Normalize::x(NormalizeBasis::Sum)),
        )
}

fn e02() -> Plot {
    Plot::new()
        .x_axis(Axis::new().no_label())
        .y_axis(Axis::new().percent(true))
        .layer(Bar::vertical_cols(data::alphabet(), "letter", "frequency").fill_opacity(0.2))
        .layer(Tick::y_cols(data::alphabet(), "letter", "frequency"))
        .layer(Rule::y(0.))
}

fn e03() -> Plot {
    Plot::new().x_axis(Axis::new().domain(-4.0..=4.0)).layer(
        Tick::x_col(data::normal_samples(500, "x", 7), "x").stroke_opacity(0.2),
    )
}
