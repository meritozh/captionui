//! Grid mark <VersionBadge version="0.6.3" />: `marks/grid.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "grid", 1, e01),
        example("marks", "grid", 2, e02),
        example("marks", "grid", 3, e03),
        example("marks", "grid", 4, e04),
    ]
}

fn e01() -> Plot {
    // The docs' `atop` toggle, checked by default.
    let atop = true;
    let plot = Plot::new()
        .x_axis(Axis::new().anchor(AxisAnchor::Top).percent(true).grid(!atop))
        .layer(
            Bar::horizontal_cols(data::alphabet(), "frequency", "letter")
                .sort_domain(SortDomain::y().by_width()),
        );
    let plot = if atop {
        plot.layer(
            GridMark::x()
                .tick_interval(Interval::from(1.))
                .stroke(Color::Background)
                .stroke_opacity(0.5),
        )
    } else {
        plot
    };
    plot.layer(Rule::x(0.))
}

/// `Plot.gridX().plot({x: {type: "linear"}})`
fn e02() -> Plot {
    GridMark::x().into_plot().x_axis(Axis::linear())
}

/// `Plot.gridX(d3.range(101), {stroke: Plot.identity, strokeOpacity: 1}).plot()`
fn e03() -> Plot {
    GridMark::x_values((0..101).map(f64::from))
        .stroke_identity()
        .stroke_opacity(1.)
        .into_plot()
}

/// `Plot.gridX({strokeDasharray: "2", strokeOpacity: 1}).plot({x: {type: "linear"}})`
fn e04() -> Plot {
    GridMark::x()
        .dash([2.])
        .stroke_opacity(1.)
        .into_plot()
        .x_axis(Axis::linear())
}
