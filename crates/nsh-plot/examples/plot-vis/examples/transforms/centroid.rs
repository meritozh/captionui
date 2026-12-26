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
    Plot::plot()
        .projection("albers-usa")
        .mark(geo(statemesh()))
        .mark(
            text(data::states())
                .centroid()
                .text("name")
                .fill("currentColor")
                .stroke("var(--vp-c-bg)"),
        )
}

/// `Plot.voronoi(counties, Plot.centroid()).plot({projection: "albers"})`
fn e02() -> Plot {
    voronoi(data::counties())
        .centroid()
        .plot()
        .projection("albers")
}

fn e03() -> Plot {
    dot(data::counties())
        .centroid()
        .plot()
        .projection("albers-usa")
}

fn e04() -> Plot {
    dot(data::counties())
        .geo_centroid()
        .plot()
        .projection("albers-usa")
}

fn e05() -> Plot {
    Plot::plot().projection(crate::examples::albers()).mark(
        dot(data::counties())
            .geo_centroid()
            .hexbin_output("r", GroupReducer::Count),
    )
}

/// Gap: `Plot.pointer` on a tip is an interaction; the snapshot shows no
/// pointer, so the tip draws nothing either way.
fn e06() -> Plot {
    Plot::plot()
        .projection("albers-usa")
        .mark(geo(statemesh()).stroke_opacity(0.2))
        .mark(geo(data::nation()))
        .mark(
            dot(data::states())
                .centroid()
                .fill("red")
                .stroke("var(--vp-c-bg-alt)"),
        )
        .mark(
            tip(data::states())
                .centroid()
                .tip_title("name")
                .pointer(),
        )
}
