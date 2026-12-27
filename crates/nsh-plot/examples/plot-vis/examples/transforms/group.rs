//! Group transform: `transforms/group.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "group", 1, e01),
        Example {
            height: 180.,
            ..example("transforms", "group", 2, e02)
        },
        Example {
            height: 180.,
            ..example("transforms", "group", 3, e03)
        },
        Example {
            height: 180.,
            ..example("transforms", "group", 4, e04)
        },
        example("transforms", "group", 5, e05),
        example("transforms", "group", 6, e06),
        example("transforms", "group", 7, e07),
        example("transforms", "group", 8, e08),
        Example {
            height: 640.,
            ..example("transforms", "group", 9, e09)
        },
        example("transforms", "group", 10, e10),
        example("transforms", "group", 11, e11),
        example("transforms", "group", 12, e12),
        example("transforms", "group", 13, e13),
        Example {
            height: 120.,
            ..example("transforms", "group", 14, e14)
        },
    ]
}

/// The x axis every sport chart shares: `{label: null, tickRotate: 90}`.
fn sport_axis() -> Axis {
    Axis::new().no_label().tick_rotate(90.)
}

/// `Plot.barY(olympians, Plot.groupX({y: "count"}, {x: "sport"}))`
fn e01() -> Plot {
    Plot::new()
        .margin_bottom(100.)
        .x_axis(sport_axis())
        .y_axis(Axis::new().grid(true))
        .layer(
            Bar::vertical_x_col(data::olympians(), "sport")
                .transform(Group::x().y_out(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// `Plot.dot(olympians, Plot.groupX({r: "count"}, {x: "sport"}))`
fn e02() -> Plot {
    Plot::new()
        .margin_bottom(100.)
        .x_axis(sport_axis())
        .radius_scale(NumericScale::new().range(0.0..=14.0))
        .layer(
            Scatter::from_data(data::olympians())
                .x_set_col("sport")
                .transform(Group::x().r(Reduce::Count)),
        )
}

/// `Plot.cell(olympians, Plot.groupX({fill: "count"}, {x: "sport"}))`
fn e03() -> Plot {
    Plot::new()
        .margin_bottom(80.)
        .x_axis(Axis::new().tick_rotate(90.))
        .color_scale(ColorScale::new().scheme(Scheme::YlGnBu))
        .layer(
            Cell::from_data(data::olympians())
                .x_col("sport")
                .transform(Group::x().fill(Reduce::Count)),
        )
}

/// `Plot.cell(olympians, Plot.groupX({fill: "mode"}, {fill: "sex", x: "sport"}))`
fn e04() -> Plot {
    Plot::new()
        .margin_bottom(80.)
        .x_axis(Axis::new().tick_rotate(90.))
        .layer(
            Cell::from_data(data::olympians())
                .fill_col("sex")
                .x_col("sport")
                .transform(Group::x().fill(Reduce::Mode)),
        )
}

/// `Plot.barY(olympians, Plot.groupX({y: "count"}, {x: "sport", fill: "sex"}))`
fn e05() -> Plot {
    Plot::new()
        .margin_bottom(100.)
        .x_axis(sport_axis())
        .y_axis(Axis::new().grid(true))
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Bar::vertical_x_col(data::olympians(), "sport")
                .fill_col("sex")
                .transform(Group::x().y_out(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// `Plot.barY(olympians, Plot.groupX({y2: "count"}, {x: "sport", fill: "sex", mixBlendMode: "multiply"}))`
fn e06() -> Plot {
    Plot::new()
        .margin_bottom(100.)
        .x_axis(sport_axis())
        .y_axis(Axis::new().grid(true))
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Bar::vertical_x_col(data::olympians(), "sport")
                .fill_col("sex")
                .blend_mode(BlendMode::Multiply)
                .transform(Group::x().y2_out(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// `Plot.barY(olympians, Plot.groupX({y2: "count"}, {x: "sex", fx: "sport", fill: "sex"}))`
///
/// Gap: a `y2` group output draws zero-height bars (see the previous
/// example); since each bar here is its own sex, a stacked `y` count is the
/// same chart.
fn e07() -> Plot {
    Plot::new()
        .margin_bottom(100.)
        .fx_axis(
            FacetAxis::new()
                .padding(0.)
                .no_label()
                .tick_rotate(90.)
                .tick_size(6.),
        )
        .x_axis(Axis::new().hidden().padding_outer(0.2))
        .y_axis(Axis::new().grid(true))
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Bar::vertical_x_col(data::olympians(), "sex")
                .facet_x_col("sport")
                .fill_col("sex")
                .transform(Group::x().y_out(Reduce::Count)),
        )
        .layer(Rule::y(0.))
}

/// `(D) => d3.sum(D, (d) => d === sex)`: how many of a group's values are
/// `sex`.
fn count_of(values: &[Value], sex: &str) -> f64 {
    values.iter().filter(|v| v.label() == sex).count() as f64
}

/// `Math.sign`, which keeps a zero (where Rust's `signum` gives one).
fn math_sign(d: f64) -> f64 {
    if d == 0. { d } else { d.signum() }
}

/// The docs' link chart of each sport's women and men.
fn e08() -> Plot {
    Plot::new()
        .margin_bottom(100.)
        .x_axis(sport_axis())
        .y_axis(Axis::new().grid(true).label("Frequency"))
        .color_scale(
            ColorScale::typed(ScaleType::Categorical)
                .domain([-1., 1.])
                .unknown(Color::hex(0xaaaaaa))
                .transform(math_sign),
        )
        .layer(Rule::y(0.))
        .layer(
            Link::from_data(data::olympians())
                .x_col("sport")
                .y1_col("sex")
                .y2_col("sex")
                .marker_start(Marker::Dot)
                .marker_end(Marker::Arrow)
                .stroke_col("sex")
                .stroke_width(2.)
                .transform(
                    Group::x()
                        .y1_out(Reduce::custom(|values, _| {
                            Value::Number(count_of(values, "female"))
                        }))
                        .y2_out(Reduce::custom(|values, _| {
                            Value::Number(count_of(values, "male"))
                        }))
                        .stroke(Reduce::custom(|values, _| {
                            Value::Number(count_of(values, "male") - count_of(values, "female"))
                        })),
                ),
        )
}

/// `Plot.barX(olympians, Plot.groupY({x: "count"}, {y: "sport", sort: {y: "x"}}))`
fn e09() -> Plot {
    Plot::new()
        .margin_left(100.)
        .x_axis(Axis::new().grid(true))
        .y_axis(Axis::new().no_label())
        .layer(
            Bar::horizontal_y_col(data::olympians(), "sport")
                .transform(Group::y().x_out(Reduce::Count))
                .sort_domain(SortDomain::y().by_x().asc()),
        )
        .layer(Rule::x(0.))
}

/// `Plot.cell(olympians, Plot.group({fill: "median"}, {fill: "weight", x: "sport", y: "sex"}))`
fn e10() -> Plot {
    Plot::new()
        .margin_bottom(80.)
        .x_axis(sport_axis())
        .y_axis(Axis::new().no_label())
        .color_scale(
            ColorScale::new()
                .label("Median weight (kg)")
                .legend(true)
                .scheme(Scheme::YlGnBu),
        )
        .layer(
            Cell::cols(data::olympians(), "sport", "sex")
                .fill_col("weight")
                .transform(Group::xy().fill(Reduce::Median)),
        )
}

/// The gold-medal axis the docs' last charts share.
fn gold_axis(y: Axis) -> Axis {
    y.label("gold")
        .label_anchor(LabelAnchor::End) // Plot's "top"
        .label_arrow(true)
        .reverse(true)
}

/// `Plot.cell(olympians, Plot.group({fill: "count"}, {x: "sport", y: "gold"}))`
fn e11() -> Plot {
    Plot::new()
        .margin_bottom(100.)
        .x_axis(sport_axis())
        .y_axis(gold_axis(Axis::new()))
        .color_scale(ColorScale::sqrt().scheme(Scheme::YlGnBu))
        .layer(
            Cell::cols(data::olympians(), "sport", "gold")
                .transform(Group::xy().fill(Reduce::Count)),
        )
}

/// `Plot.dot(olympians, Plot.group({r: "count"}, {x: "sport", y: "gold"}))`
fn e12() -> Plot {
    Plot::new()
        .margin_bottom(100.)
        .x_axis(sport_axis())
        .y_axis(gold_axis(Axis::point()))
        .radius_scale(NumericScale::new().range(0.0..=12.0))
        .layer(
            Scatter::cols(data::olympians(), "sport", "gold")
                .transform(Group::xy().r(Reduce::Count)),
        )
}

/// `Plot.dot(olympians, Plot.group({r: "count"}, {x: "sport", y: "gold", stroke: "sex"}))`
fn e13() -> Plot {
    Plot::new()
        .margin_bottom(100.)
        .x_axis(sport_axis())
        .y_axis(gold_axis(Axis::point()))
        .radius_scale(NumericScale::new().range(0.0..=12.0))
        .layer(
            Scatter::cols(data::olympians(), "sport", "gold")
                .stroke_col("sex")
                .transform(Group::xy().r(Reduce::Count)),
        )
}

/// Each sport's share of athletes, stacked: `Plot.stackX({order: "x",
/// reverse: true}, Plot.groupZ({x: "proportion"}, {z: "sport", …}))`.
///
/// Gap: `Plot.filter((D) => D.length > 200, …)` filters the groups, and the
/// mark's `filter` sees only records; the text output's reducer leaves the
/// smaller sports blank instead.
fn e14() -> Plot {
    let stack = || Stack::x().order(StackOrder::Value).reverse(true);
    Plot::new()
        .height(100.)
        .x_axis(Axis::new().percent(true))
        .layer(
            Bar::horizontal_data(data::olympians())
                .series_col("sport")
                .fill_opacity(0.2)
                .inset(0.5)
                .transform(Group::z().x_out(Reduce::Proportion))
                .transform(stack()),
        )
        .layer(
            Text::from_data(data::olympians())
                .series_col("sport")
                .text_col("sport")
                .rotate(90.)
                .transform(
                    Group::z().x_out(Reduce::Proportion).text(Reduce::custom(
                        |values, records| {
                            if values.len() > 200 && records.len() > 200 {
                                values.first().cloned().unwrap_or(Value::Null)
                            } else {
                                Value::Null
                            }
                        },
                    )),
                )
                .transform(stack()),
        )
        .layer(Rule::x_values([0., 1.]))
}
