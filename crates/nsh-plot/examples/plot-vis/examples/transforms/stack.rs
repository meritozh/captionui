//! Stack transform: `transforms/stack.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "stack", 1, e01),
        example("transforms", "stack", 2, e02),
        example("transforms", "stack", 3, e03),
        example("transforms", "stack", 4, e04),
        example("transforms", "stack", 5, e05),
        example("transforms", "stack", 6, e06),
        example("transforms", "stack", 7, e07),
        example("transforms", "stack", 8, e08),
        example("transforms", "stack", 9, e09),
        Example {
            height: 640.,
            ..example("transforms", "stack", 10, e10)
        },
        Example {
            height: 200.,
            ..example("transforms", "stack", 11, e11)
        },
    ]
}

/// The revenue axis the RIAA charts share, with the docs'
/// `transform: (d) => d / 1000` (millions to billions).
fn revenue_axis() -> Axis {
    Axis::new()
        .grid(true)
        .label("Annual revenue (billions, adj.)")
        .transform(|d| d / 1000.)
}

/// `Plot.areaY(crimea, {x: "date", y: "deaths", fill: "cause"})`
fn e01() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .color_scale(ColorScale::new().legend(true))
        .layer(Area::vertical_cols(data::crimea(), "date", "deaths").fill_col("cause"))
        .layer(Rule::y(0.))
}

/// `Plot.rectY(crimea, {x: "date", y: "deaths", interval: "month", fill: "cause"})`
fn e02() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(
            Rect::vertical_cols(data::crimea(), "date", "deaths")
                .interval(Interval::Month)
                .fill_col("cause"),
        )
        .layer(Rule::y(0.))
}

/// `Plot.barY(crimea, {x: "date", y: "deaths", fill: "cause"})` over a
/// monthly x, each tick its month's initial.
fn e03() -> Plot {
    Plot::new()
        .x_axis(
            Axis::new()
                .interval(Interval::Month)
                .tick_format(|v: &Value| {
                    v.as_date()
                        .map(|d| format_time("%B", d).chars().take(1).collect())
                        .unwrap_or_default()
                })
                .no_label(),
        )
        .y_axis(Axis::new().grid(true))
        .layer(Bar::vertical_cols(data::crimea(), "date", "deaths").fill_col("cause"))
        .layer(Rule::y(0.))
}

/// `Plot.barX(alphabet, Plot.stackX({x: "frequency", …}))` with each letter
/// labelled in its bar.
fn e04() -> Plot {
    Plot::new()
        .x_axis(Axis::new().percent(true))
        .layer(
            Bar::horizontal_data(data::alphabet())
                .x_col("frequency")
                .fill_opacity(0.3)
                .inset(0.5)
                .transform(Stack::x()),
        )
        .layer(
            Text::x_data(data::alphabet())
                .x_col("frequency")
                .text_col("letter")
                .transform(Stack::x()),
        )
        .layer(Rule::x_values([0., 1.]))
}

/// `Plot.areaY(riaa, {x: "year", y: "revenue", z: "format", fill: "group", order})`,
/// with the docs' default `order` of `"appearance"`.
fn e05() -> Plot {
    Plot::new()
        .y_axis(revenue_axis())
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Area::vertical_cols(data::riaa(), "year", "revenue")
                .series_col("format")
                .fill_col("group")
                .transform(Stack::y().order(StackOrder::Appearance)),
        )
        .layer(Rule::y(0.))
}

/// `Plot.stackY({order: "appearance", reverse}, …)`, with the docs' default
/// `reverse` of `true`.
fn e06() -> Plot {
    Plot::new()
        .y_axis(revenue_axis())
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Area::vertical_cols(data::riaa(), "year", "revenue")
                .series_col("format")
                .fill_col("group")
                .transform(Stack::y().order(StackOrder::Appearance).reverse(true)),
        )
        .layer(Rule::y(0.))
}

/// `Plot.areaY(riaa, {…, order: "value"})`
fn e07() -> Plot {
    Plot::new()
        .y_axis(revenue_axis())
        .layer(
            Area::vertical_cols(data::riaa(), "year", "revenue")
                .series_col("format")
                .fill_col("group")
                .transform(Stack::y().order(StackOrder::Value)),
        )
        .layer(Rule::y(0.))
}

/// `Plot.areaY(riaa, {…, offset})`, with the docs' default `offset` of
/// `"wiggle"`.
fn e08() -> Plot {
    Plot::new().y_axis(revenue_axis()).layer(
        Area::vertical_cols(data::riaa(), "year", "revenue")
            .series_col("format")
            .fill_col("group")
            .transform(Stack::y().offset(Offset::Wiggle)),
    )
}

/// `Plot.stackY({offset: "normalize", order: "group", reverse: true}, …)`
///
/// Gap: ordering a stack by another channel (`order: "group"`) is missing;
/// the port spells the formats out in their groups' order.
fn e09() -> Plot {
    let riaa = data::riaa();
    let mut formats: Vec<(Value, Value)> = Vec::new();
    for d in riaa.rows() {
        let format = d.value("format");
        if !formats.iter().any(|(f, _)| *f == format) {
            formats.push((format, d.value("group")));
        }
    }
    // A stable sort keeps each group's formats in their data order.
    formats.sort_by(|a, b| a.1.cmp(&b.1));
    Plot::new()
        .y_axis(Axis::new().label("Annual revenue (%)").percent(true))
        .layer(
            Area::vertical_cols(riaa, "year", "revenue")
                .series_col("format")
                .fill_col("group")
                .transform(
                    Stack::y()
                        .offset(Offset::Normalize)
                        .order(StackOrder::Explicit(
                            formats.into_iter().map(|(f, _)| f).collect(),
                        ))
                        .reverse(true),
                ),
        )
        .layer(Rule::y_values([0., 1.]))
}

/// Congress's members by age, men stacked up and women down:
/// `Plot.dot(congress, Plot.stackY2({x: (d) => 2023 - d.birthday.getUTCFullYear(), y: (d) => d.gender === "M" ? 1 : -1, …}))`.
fn e10() -> Plot {
    Plot::new()
        .aspect_ratio(1.)
        .x_axis(Axis::new().label("Age (years)"))
        .y_axis(
            Axis::new()
                .grid(true)
                .label("← Women · Men →")
                .label_anchor(LabelAnchor::Center)
                .tick_format(|v: &Value| format!("{}", v.as_number().unwrap_or(0.).abs())),
        )
        .layer(
            Scatter::new(
                data::congress(),
                |d| 2023. - d.date("birthday").map_or(f64::NAN, |b| b.year() as f64),
                |d| {
                    if d.value("gender").label() == "M" {
                        1.
                    } else {
                        -1.
                    }
                },
            )
            .fill_col("gender")
            .tip_title_col("full_name")
            .transform(Stack::y().anchor(StackAnchor::End)),
        )
        .layer(Rule::y(0.))
}

/// The docs' `Likert` responses and their weights.
const LIKERT: [(&str, f64); 5] = [
    ("Strongly Disagree", -1.),
    ("Disagree", -1.),
    ("Neutral", 0.),
    ("Agree", 1.),
    ("Strongly Agree", 1.),
];

/// The survey as a diverging stacked bar per question, with the docs'
/// custom Likert stack `order` and `offset`.
fn e11() -> Plot {
    let order: Vec<Value> = LIKERT.iter().map(|(r, _)| Value::text(*r)).collect();
    // The docs' `Likert(responses).offset`: shift each stack so the
    // negative responses (and half the neutral ones) fall left of zero.
    let offset = Offset::custom(|stacks, x1, x2, z| {
        let weight = |z: &Value| {
            LIKERT
                .iter()
                .find(|(r, _)| *r == &*z.label())
                .map_or(0., |(_, w)| *w)
        };
        for stack in stacks {
            let k: f64 = stack
                .iter()
                .map(|&i| (x2[i] - x1[i]) * (1. - weight(&z[i])))
                .filter(|v| v.is_finite())
                .sum::<f64>()
                / 2.;
            for &i in stack {
                x1[i] -= k;
                x2[i] -= k;
            }
        }
    });
    Plot::new()
        .x_axis(Axis::new().tick_format(|v: &Value| format!("{}", v.as_number().unwrap_or(0.).abs())))
        .color_scale(
            ColorScale::new()
                .domain(order.clone())
                .scheme(Scheme::RdBu)
                .legend(true),
        )
        .layer(
            Bar::horizontal_data(data::survey())
                .facet_y_col("Question")
                .fill_col("Response")
                .transform(Group::z().x_out(Reduce::Count))
                .transform(
                    Stack::x()
                        .order(StackOrder::Explicit(order))
                        .offset(offset),
                ),
        )
        .layer(Rule::x(0.))
}
