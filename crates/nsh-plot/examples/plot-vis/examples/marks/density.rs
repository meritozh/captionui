//! Density mark <VersionBadge version="0.5.1" />: `marks/density.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "density", 1, e01),
        example("marks", "density", 2, e02),
        example("marks", "density", 3, e03),
        Example {
            height: 120.,
            ..example("marks", "density", 4, e04)
        },
        example("marks", "density", 5, e05),
        example("marks", "density", 6, e06),
        example("marks", "density", 7, e07),
        example("marks", "density", 8, e08),
        example("marks", "density", 9, e09),
    ]
}

/// The docs' sliders, at their initial values.
const SKEW: f64 = 0.;
const BANDWIDTH: f32 = 20.;
const THRESHOLDS: usize = 20;

/// `penguins.filter((d) => d.sex)`.
fn sexed_penguins() -> Dataset {
    data::penguins()
        .rows()
        .iter()
        .filter(|row| row.text("sex").is_some_and(|sex| !sex.is_empty()))
        .cloned()
        .collect()
}

fn e01() -> Plot {
    Plot::new()
        .inset(10.)
        .layer(
            Density::xy_cols(data::faithful(), "waiting", "eruptions")
                .stroke(Color::blue())
                .stroke_width(0.25),
        )
        .layer(
            Density::xy_cols(data::faithful(), "waiting", "eruptions")
                .stroke(Color::blue())
                .thresholds(4),
        )
        .layer(
            Scatter::cols(data::faithful(), "waiting", "eruptions")
                .fill(Color::Current)
                .radius(1.5),
        )
}

fn e02() -> Plot {
    Plot::new()
        .inset(20.)
        .layer(
            Density::xy_cols(data::faithful(), "waiting", "eruptions").bandwidth(BANDWIDTH),
        )
        .layer(Scatter::cols(data::faithful(), "waiting", "eruptions"))
}

fn e03() -> Plot {
    Plot::new()
        .inset(20.)
        .layer(
            Density::xy_cols(data::faithful(), "waiting", "eruptions").thresholds(THRESHOLDS),
        )
        .layer(Scatter::cols(data::faithful(), "waiting", "eruptions"))
}

fn e04() -> Plot {
    Plot::new()
        .height(100.)
        .inset(10.)
        .layer(
            Density::contour_x_col(data::faithful(), "waiting")
                .stroke(Color::blue())
                .stroke_width(0.25)
                .bandwidth(10.),
        )
        .layer(
            Density::contour_x_col(data::faithful(), "waiting")
                .stroke(Color::blue())
                .thresholds(4)
                .bandwidth(10.),
        )
        .layer(
            Scatter::from_data(data::faithful())
                .x_set_col("waiting")
                .fill(Color::Current)
                .radius(1.5),
        )
}

fn e05() -> Plot {
    Plot::new()
        .projection(GeoProjection::albers())
        .color_scale(ColorScale::sequential(Scheme::YlGnBu))
        .layer(
            Density::xy_cols(data::walmarts(), "longitude", "latitude")
                .bandwidth(10.)
                .fill_col("density"),
        )
        .layer(Geo::shape(data::statemesh()).stroke_opacity(0.3))
        .layer(Geo::shape(data::nation()))
        .layer(
            Scatter::cols(data::walmarts(), "longitude", "latitude")
                .radius(1.)
                .fill(Color::Current),
        )
}

fn e06() -> Plot {
    Plot::new()
        .inset(10.)
        .grid(true)
        .x_axis(Axis::log())
        .y_axis(Axis::log())
        .layer(Density::xy_cols(data::diamonds(), "carat", "price").stroke_col("density"))
}

fn e07() -> Plot {
    Plot::new()
        .layer(
            Density::xy_cols(data::penguins(), "flipper_length_mm", "culmen_length_mm")
                .facet_x_col("island")
                .stroke_col("density")
                .clip(true),
        )
        .layer(Frame::new())
}

/// `(d) => d.sex === "FEMALE" ? 1 - skew : 1 + skew`.
fn skewed(d: &Row) -> f64 {
    if d.value("sex").label() == "FEMALE" {
        1. - SKEW
    } else {
        1. + SKEW
    }
}

fn e08() -> Plot {
    // Gap: `strokeOpacity` takes only a constant, not the docs' channel; at
    // the slider's initial skew of 0 the channel is 1 for every row, as here.
    Plot::new()
        .inset(10.)
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Density::xy_cols(sexed_penguins(), "flipper_length_mm", "culmen_length_mm")
                .weight(skewed)
                .stroke_opacity(0.5)
                .clip(true),
        )
        .layer(
            Scatter::cols(sexed_penguins(), "flipper_length_mm", "culmen_length_mm")
                .stroke_col("sex")
                .stroke_opacity((1. + SKEW) as f32),
        )
        .layer(Frame::new())
}

fn e09() -> Plot {
    let species = ["Adelie", "Chinstrap", "Gentoo"];
    let plot = Plot::new()
        .inset(10.)
        .color_scale(ColorScale::new().legend(true));
    species
        .into_iter()
        .fold(plot, |plot, s| {
            plot.layer(
                Density::xy_cols(data::penguins(), "flipper_length_mm", "culmen_length_mm")
                    .weight(move |d| {
                        if d.value("species").label() == s {
                            1.
                        } else {
                            -1.
                        }
                    })
                    .fill_by(move |_| s)
                    .fill_opacity(0.2)
                    .threshold_values([0.05]),
            )
        })
        .layer(
            Scatter::cols(data::penguins(), "flipper_length_mm", "culmen_length_mm")
                .stroke_col("species"),
        )
        .layer(Frame::new())
}
