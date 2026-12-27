//! Centroid transform: `transforms/centroid.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        Example {
            height: 400.,
            ..example("transforms", "centroid", 1, e01)
        },
        example("transforms", "centroid", 2, e02),
        example("transforms", "centroid", 3, e03),
        example("transforms", "centroid", 4, e04),
        example("transforms", "centroid", 5, e05),
        example("transforms", "centroid", 6, e06),
    ]
}

/// This page's `statemesh`: `topojson.mesh(us, us.objects.states)`, every
/// state border once (the outer coast included).
fn statemesh() -> Geometry {
    data::us().mesh("states", None)
}

fn e01() -> Plot {
    Plot::new()
        .projection("albers-usa")
        .layer(Geo::shape(statemesh()))
        .layer(
            Text::from_data(data::states())
                .transform(GeoCentroid)
                .text_col("name")
                .fill(Color::Current)
                .stroke(Color::Background),
        )
}

/// `Plot.voronoi(counties, Plot.centroid()).plot({projection: "albers"})`
fn e02() -> Plot {
    Voronoi::from_data(data::counties())
        .transform(GeoCentroid)
        .into_plot()
        .projection("albers")
}

fn e03() -> Plot {
    Scatter::from_data(data::counties())
        .transform(GeoCentroid)
        .into_plot()
        .projection("albers-usa")
}

fn e04() -> Plot {
    Scatter::from_data(data::counties())
        .transform(GeoCentroid)
        .into_plot()
        .projection("albers-usa")
}

fn e05() -> Plot {
    Plot::new()
        .projection(crate::examples::albers())
        .layer(
            Scatter::from_data(data::counties())
                .transform(GeoCentroid)
                .transform(HexbinTransform::new(20.).r(Reduce::Count)),
        )
}

/// Gap: `Plot.pointer` on a tip is an interaction; the snapshot shows no
/// pointer, so the tip draws nothing either way.
fn e06() -> Plot {
    Plot::new()
        .projection("albers-usa")
        .layer(Geo::shape(statemesh()).stroke_opacity(0.2))
        .layer(Geo::shape(data::nation()))
        .layer(
            Scatter::from_data(data::states())
                .transform(GeoCentroid)
                .fill(Color::red())
                .stroke(Color::Background),
        )
        .layer(
            TipMark::from_data(data::states())
                .transform(GeoCentroid)
                .tip_title_col("name")
                .pointer(),
        )
}
