//! Frame mark: `marks/frame.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "frame", 1, e01),
        example("marks", "frame", 2, e02),
        example("marks", "frame", 3, e03),
        example("marks", "frame", 4, e04),
        example("marks", "frame", 5, e05),
        example("marks", "frame", 6, e06),
    ]
}

/// `Plot.frame().plot({x: {domain: [0, 1], grid: true}})`
fn e01() -> Plot {
    Frame::new()
        .into_plot()
        .x_axis(Axis::new().domain(0.0..=1.0).grid(true))
}

fn e02() -> Plot {
    // The docs' `framed` toggle, checked by default.
    let framed = true;
    let plot = Plot::new().grid(true).inset(10.);
    let plot = if framed { plot.layer(Frame::new()) } else { plot };
    plot.layer(
        Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
            .fill(Color::hex(0xeeeeee)),
    )
    .layer(
        Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
            .facet_x_col("species"),
    )
}

/// `Plot.frame({stroke: "red"}).plot({x: {domain: [0, 1], grid: true}})`
fn e03() -> Plot {
    Frame::new()
        .stroke(Color::red())
        .into_plot()
        .x_axis(Axis::new().domain(0.0..=1.0).grid(true))
}

fn e04() -> Plot {
    Plot::new()
        .inset(30.)
        .layer(Frame::new().fill_value(0.))
        .layer(
            Density::xy_cols(data::faithful(), "waiting", "eruptions").fill_col("density"),
        )
}

fn e05() -> Plot {
    Plot::new()
        .margin_left(80.)
        .inset(10.)
        .layer(Frame::new().facet_y("Gentoo"))
        .layer(
            Scatter::from_data(data::penguins())
                .x_set_col("body_mass_g")
                .facet_y_col("species"),
        )
}

fn e06() -> Plot {
    Plot::new()
        .x_axis(Axis::new().domain(0.0..=1.0).grid(true))
        .layer(Frame::new().stroke(Color::red()).anchor(AxisAnchor::Bottom))
}
