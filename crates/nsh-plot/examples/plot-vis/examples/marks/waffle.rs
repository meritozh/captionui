//! Waffle mark <VersionBadge version="0.6.16" pr="2040" />: `marks/waffle.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "waffle", 1, e01),
        example("marks", "waffle", 2, e02),
        example("marks", "waffle", 3, e03),
        example("marks", "waffle", 4, e04),
        Example {
            height: 260.,
            ..example("marks", "waffle", 5, e05)
        },
        Example {
            height: 240.,
            ..example("marks", "waffle", 6, e06)
        },
    ]
}

/// The docs' `survey`.
fn survey() -> Dataset {
    Dataset::new(
        [
            ("don’t go out after dark", 96.),
            ("do no activities other than school", 89.),
            (
                "engage in political discussion and social movements, including online",
                10.,
            ),
            (
                "would like to do activities but are prevented by safety concerns",
                73.,
            ),
        ]
        .map(|(question, yes)| {
            Row::empty()
                .with("question", Value::text(question))
                .with("yes", Value::Number(yes))
        }),
    )
}

/// `Plot.waffleY([212, 207, 315, 11], {x: ["apples", "bananas", "oranges",
/// "pears"]}).plot({height: 420})`; the parallel `x` array is zipped into
/// the data.
fn e01() -> Plot {
    let fruit = [
        ("apples", 212.),
        ("bananas", 207.),
        ("oranges", 315.),
        ("pears", 11.),
    ];
    // Plot's array channels carry no name, so its axes go unlabelled.
    Waffle::vertical(fruit, |&(x, _)| x, |&(_, y)| y)
        .into_plot()
        .height(420.)
        .x_axis(Axis::new().no_label())
        .y_axis(Axis::new().no_label())
}

/// `Plot.waffleY(olympians, Plot.groupX({y: "count"}, {x: "sex"})).plot({x: {label: null}})`
fn e02() -> Plot {
    Waffle::vertical_data(data::olympians())
        .x_col("sex")
        .transform(Group::x())
        .into_plot()
        .x_axis(Axis::new().no_label())
}

/// The docs' unit picker starts at 10.
fn e03() -> Plot {
    Plot::new()
        .fx_axis(FacetAxis::new().interval(Interval::Years(5)).no_label())
        .layer(
            Waffle::vertical_data(data::olympians())
                .facet_x_col("date_of_birth")
                .unit(10.)
                .transform(Group::z().y_out(Reduce::Count)),
        )
}

fn e04() -> Plot {
    Plot::new()
        .fx_axis(FacetAxis::new().interval(Interval::Step(10.)))
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Waffle::vertical_data(data::olympians())
                .fill_col("sex")
                .sort_col("sex")
                .facet_x_col("weight")
                .unit(10.)
                .transform(Group::z().y_out(Reduce::Count)),
        )
}

/// `rx: "100%"` is a corner radius past half the cell, which clamps to a
/// circle as SVG's does.
fn e05() -> Plot {
    Plot::new()
        .no_axes()
        .no_labels()
        .height(260.)
        .margin_top(20.)
        .margin_bottom(70.)
        .title("Subdued")
        .subtitle("Of 120 surveyed Syrian teenagers:")
        .layer(
            FacetAxisMark::fx()
                .line_width(10.)
                .anchor(AxisAnchor::Bottom)
                .dy(20.),
        )
        .layer(
            Waffle::vertical_data([()])
                .y_by(|_| 120.)
                .fill_opacity(0.4)
                .corner_radius(100.),
        )
        .layer(
            Waffle::vertical_data(survey())
                .facet_x_col("question")
                .y_col("yes")
                .corner_radius(100.)
                .fill(Color::orange()),
        )
        .layer(
            Text::from_data(survey())
                .facet_x_col("question")
                .text_by(|d| format!("{}%", (d.num("yes") / 120. * 100.).round()))
                .frame_anchor(FrameAnchor::Bottom)
                .line_anchor(LineAnchor::Top)
                .dy(6.)
                .fill(Color::orange())
                .font_size(24.)
                .font_weight(700),
        )
}

/// The docs' apples slider starts at 512.
fn e06() -> Plot {
    let apples = [("apples", 512.)];
    // Plot's array channels carry no name, so its axes go unlabelled.
    Waffle::horizontal(apples, |&(_, x)| x, |&(y, _)| y)
        .into_plot()
        .height(240.)
        .x_axis(Axis::new().no_label())
        .y_axis(Axis::new().no_label())
}
