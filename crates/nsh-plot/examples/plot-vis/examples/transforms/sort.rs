//! Sort transform: `transforms/sort.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "sort", 1, e01),
        example("transforms", "sort", 2, e02),
        Example {
            height: 180.,
            ..example("transforms", "sort", 3, e03)
        },
    ]
}

/// Counties as dots sized by population, the largest drawn first:
/// `sort: {channel: "-r"}`.
///
/// Gap: a sort by channel is missing; sorting on the `population` field,
/// which the `r` channel reads, gives the same order.
fn e01() -> Plot {
    Plot::new()
        .projection("albers-usa")
        .layer(Geo::shape(data::us().mesh("states", None)).stroke_opacity(0.4))
        .layer(
            Scatter::from_data(data::counties())
                .transform(GeoCentroid)
                .radius_col("population")
                .fill(Color::Current)
                .stroke(Color::Background)
                .stroke_width(1.)
                .sort_desc_col("population"),
        )
}

/// Michigan's metro divisions drawn red, on top of the rest:
/// `sort: (d) => /, MI /.test(d.division)`.
fn e02() -> Plot {
    let michigan = |d: &Row| d.value("division").label().contains(", MI ");
    Plot::new()
        .y_axis(Axis::new().grid(true).label("Unemployment (%)"))
        .color_scale(
            ColorScale::new()
                .domain([false, true])
                .colors([Color::hex(0xcccccc), Color::red()]),
        )
        .layer(Rule::y(0.))
        .layer(
            Line::cols(data::bls_metro_unemployment(), "date", "unemployment")
                .series_col("division")
                .sort_by(michigan)
                .stroke_by(michigan),
        )
}

/// `Plot.dotX(cars, Plot.dodgeY({x: "weight (lb)", title: "name", fill: "currentColor", sort: {channel: "x", order}}))`,
/// with the docs' default `order` of `"ascending"`.
fn e03() -> Plot {
    Plot::new().height(180.).layer(
        Scatter::x_col(data::cars(), "weight (lb)")
            .tip_title_col("name")
            .fill(Color::Current)
            .sort_col("weight (lb)")
            .transform(Dodge::y(DodgeAnchor::End)),
    )
}
