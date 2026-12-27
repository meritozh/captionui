//! Bin transform: `transforms/bin.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "bin", 1, e01),
        example("transforms", "bin", 2, e02),
        example("transforms", "bin", 3, e03),
        example("transforms", "bin", 4, e04),
        example("transforms", "bin", 5, e05),
        example("transforms", "bin", 6, e06),
        example("transforms", "bin", 7, e07),
        example("transforms", "bin", 8, e08),
        example("transforms", "bin", 9, e09),
        example("transforms", "bin", 10, e10),
        example("transforms", "bin", 11, e11),
        example("transforms", "bin", 12, e12),
        example("transforms", "bin", 13, e13),
    ]
}

/// `Plot.rectY(olympians, Plot.binX({y: "count"}, {x: "weight"}))`
fn e01() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .transform(Bin::auto().y(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// `Plot.rect(olympians, Plot.binX({fill: "count"}, {x: "weight"}))`
fn e02() -> Plot {
    Rect::from_data(data::olympians())
        .x_col("weight")
        .transform(Bin::auto().fill(Reduce::Count))
        .into_plot()
        .color_scale(ColorScale::new().scheme(Scheme::YlGnBu))
}

/// `Plot.rectY(olympians, Plot.binX({y: "count"}, {x: "weight", fill: "sex"}))`
fn e03() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .fill_col("sex")
                .transform(Bin::auto().y(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// `Plot.binX({y2: "count"}, {x: "weight", fill: "sex", mixBlendMode: "multiply"})`
fn e04() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .fill_col("sex")
                .blend_mode(BlendMode::Multiply)
                .transform(Bin::auto().y2(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// `Plot.rectX(olympians, Plot.binY({x: "count"}, {y: "weight"}))`
fn e05() -> Plot {
    Plot::new()
        .x_axis(Axis::new().grid(true))
        .layer(
            Rect::horizontal_col(data::olympians(), "weight")
                .transform(Bin::auto().x(Reduce::Count)),
        )
        .layer(Rule::x(0.))
}

/// `Plot.rect(olympians, Plot.bin({fill: "count"}, {x: "weight", y: "height"}))`
fn e06() -> Plot {
    Rect::from_data(data::olympians())
        .x_col("weight")
        .y_col("height")
        .transform(Bin::auto().fill(Reduce::Count))
        .into_plot()
        .color_scale(ColorScale::new().scheme(Scheme::YlGnBu))
}

/// `Plot.dot(olympians, Plot.bin({r: "count"}, {x: "weight", y: "height"}))`
fn e07() -> Plot {
    Plot::new()
        .radius_scale(NumericScale::new().range(0.0..=6.0))
        .layer(
            Scatter::cols(data::olympians(), "weight", "height")
                .transform(Bin::auto().r(Reduce::Count)),
        )
}

/// `Plot.dot(olympians, Plot.bin({r: "count"}, {x: "weight", y: "height", stroke: "sex"}))`
fn e08() -> Plot {
    Plot::new()
        .radius_scale(NumericScale::new().range(0.0..=6.0))
        .layer(
            Scatter::cols(data::olympians(), "weight", "height")
                .stroke_col("sex")
                .transform(Bin::auto().r(Reduce::Count)),
        )
}

/// `Plot.dot(olympians, Plot.binX({r: "count"}, {x: "weight"}))`
fn e09() -> Plot {
    Plot::new()
        .radius_scale(NumericScale::new().range(0.0..=14.0))
        .layer(
            Scatter::from_data(data::olympians())
                .x_set_col("weight")
                .transform(Bin::auto().r(Reduce::Count)),
        )
}

/// `Plot.areaY(…, Plot.binX({y: "count", filter: null}, …))` and a `lineY`.
fn e10() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(
            Area::vertical_x_col(data::olympians(), "weight")
                .fill_opacity(0.2)
                .transform(Bin::auto().y(Reduce::Count).keep_empty()),
        )
        .layer(
            Line::y_x_col(data::olympians(), "weight")
                .transform(Bin::auto().y(Reduce::Count).keep_empty()),
        )
        .layer(Rule::y(0.))
}

/// `Plot.rectY(olympians, Plot.binX({y: "count"}, {x: "weight", cumulative}))`,
/// with the docs' `cumulative` toggle on.
fn e11() -> Plot {
    Plot::new()
        .margin_left(60.)
        .y_axis(Axis::new().grid(true))
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .transform(Bin::auto().cumulative(Cumulative::Forward).y(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// The sports ordered by their athletes' median weight, the docs'
/// `d3.groupSort(…, (g) => d3.median(g, (d) => d.weight), (d) => d.sport)`.
/// Worked out once per thread, like the dataset it reads.
fn sports_by_median_weight() -> Vec<Value> {
    thread_local! {
        static SPORTS: std::cell::OnceCell<Vec<Value>> = const { std::cell::OnceCell::new() };
    }
    SPORTS.with(|sports| sports.get_or_init(group_sports_by_median_weight).clone())
}

fn group_sports_by_median_weight() -> Vec<Value> {
    let mut groups: Vec<(Value, Vec<f64>)> = Vec::new();
    for row in data::olympians().rows() {
        let Some(weight) = row.number("weight") else {
            continue;
        };
        let sport = row.value("sport");
        match groups.iter_mut().find(|(key, _)| *key == sport) {
            Some((_, weights)) => weights.push(weight),
            None => groups.push((sport, vec![weight])),
        }
    }
    let median = |values: &mut Vec<f64>| {
        values.sort_by(f64::total_cmp);
        let n = values.len();
        if n % 2 == 1 {
            values[n / 2]
        } else {
            (values[n / 2 - 1] + values[n / 2]) / 2.
        }
    };
    let mut keyed: Vec<(f64, Value)> = groups
        .into_iter()
        .map(|(sport, mut weights)| (median(&mut weights), sport))
        .collect();
    // d3.groupSort breaks ties by the key, ascending.
    keyed.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.as_text().map(|s| s.as_str()).cmp(&b.1.as_text().map(|s| s.as_str())))
    });
    keyed.into_iter().map(|(_, sport)| sport).collect()
}

/// `Plot.rect(olympians, Plot.binX({fill: "proportion-facet"}, {x: "weight", fy: "sport", inset: 0.5}))`
fn e12() -> Plot {
    Plot::new()
        .margin_left(100.)
        .padding(0.)
        .x_axis(Axis::new().grid(true))
        .fy_axis(FacetAxis::new().domain(sports_by_median_weight()))
        .color_scale(ColorScale::new().scheme(Scheme::YlGnBu))
        .layer(
            Rect::from_data(data::olympians())
                .x_col("weight")
                .facet_y_col("sport")
                .inset(0.5)
                .transform(Bin::auto().fill(Reduce::Proportion)),
        )
}

/// `Plot.rectY(olympians, Plot.binX({y: "count"}, {x: "weight", inset: 0}))`
fn e13() -> Plot {
    Plot::new()
        .x_axis(Axis::new().round(true))
        .y_axis(Axis::new().grid(true))
        .layer(
            Rect::vertical_col(data::olympians(), "weight")
                .inset(0.)
                .transform(Bin::auto().y(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}
