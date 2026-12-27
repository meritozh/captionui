//! Dot mark: `marks/dot.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "dot", 1, e01),
        example("marks", "dot", 2, e02),
        example("marks", "dot", 3, e03),
        example("marks", "dot", 4, e04),
        Example {
            height: 640.,
            ..example("marks", "dot", 5, e05)
        },
        example("marks", "dot", 6, e06),
        example("marks", "dot", 7, e07),
        Example {
            height: 660.,
            ..example("marks", "dot", 8, e08)
        },
        example("marks", "dot", 9, e09),
        example("marks", "dot", 10, e10),
        example("marks", "dot", 11, e11),
        example("marks", "dot", 12, e12),
        example("marks", "dot", 13, e13),
    ]
}

/// `Plot.dot(cars, {x: "economy (mpg)", y: "power (hp)"}).plot({grid: true})`
fn e01() -> Plot {
    Scatter::cols(data::cars(), "economy (mpg)", "power (hp)")
        .into_plot()
        .grid(true)
}

fn e02() -> Plot {
    Plot::new()
        .grid(true)
        .inset(10.)
        .x_axis(Axis::new().label("Fuel consumption (gallons per 100 miles)"))
        .y_axis(Axis::new().label("Horsepower"))
        .layer(
            Scatter::from_data(data::cars())
                .x_by(|d| 100. / d.num("economy (mpg)"))
                .y_set_col("power (hp)"),
        )
}

fn e03() -> Plot {
    Plot::new()
        .y_axis(
            Axis::new()
                .grid(true)
                .tick_format("+f")
                .label("Surface temperature anomaly (°F)"),
        )
        .color_scale(ColorScale::sequential(Scheme::BuRd))
        .layer(Rule::y(0.))
        .layer(Scatter::cols(data::gistemp(), "Date", "Anomaly").stroke_col("Anomaly"))
}

fn e04() -> Plot {
    Plot::new()
        .grid(true)
        .x_axis(
            Axis::new()
                .label("Daily change (%)")
                .tick_format("+f")
                .percent(true),
        )
        .y_axis(Axis::log().label("Daily trading volume"))
        .layer(Rule::x(0.))
        .layer(
            Scatter::from_data(data::aapl())
                .x_by(|d| (d.num("Close") - d.num("Open")) / d.num("Open"))
                .y_set_col("Volume")
                .radius_col("Volume"),
        )
}

fn e05() -> Plot {
    Plot::new()
        .height(640.)
        .margin_left(60.)
        .grid(true)
        .x_axis(Axis::new().label("Carats"))
        .y_axis(Axis::new().label("Price ($)"))
        .radius_scale(NumericScale::new().range(0.0..=20.0))
        .layer(
            Scatter::cols(data::diamonds(), "carat", "price")
                .transform(Bin::count(100).r(Reduce::Count)),
        )
}

/// `Plot.dot(alphabet, {x: "letter", r: "frequency"}).plot()`
fn e06() -> Plot {
    Scatter::from_data(data::alphabet())
        .x_set_col("letter")
        .radius_col("frequency")
        .into_plot()
}

fn e07() -> Plot {
    Plot::new()
        .x_axis(Axis::new().no_label().tick_padding(6.).tick_size(0.))
        .y_axis(Axis::new().percent(true))
        .layer(
            Rule::x_col(data::alphabet(), "letter")
                .y_set_col("frequency")
                .stroke_width(2.),
        )
        .layer(
            Scatter::cols(data::alphabet(), "letter", "frequency")
                .fill(Color::Current)
                .radius(4.),
        )
}

fn e08() -> Plot {
    let (stateage, ages) = data::stateage();
    let ages: Vec<Value> = ages.into_iter().map(Value::text).collect();
    // `xy`: each state's population share by age, Plot.normalizeX with the
    // sum basis, grouped by state.
    let xy = |mark: Scatter<'static, Row>| {
        mark.x_set_col("population")
            .y_set_col("state")
            .series_col("state")
            .transform(Normalize::x(NormalizeBasis::Sum))
    };
    Plot::new()
        .height(660.)
        .no_axes()
        .grid(true)
        .x_axis(
            Axis::new()
                .anchor(AxisAnchor::Top)
                .label("Population (%)")
                .percent(true),
        )
        .color_scale(
            ColorScale::sequential(Scheme::Spectral)
                .domain(ages)
                .legend(true),
        )
        .layer(Rule::x(0.))
        .layer(
            Rule::y_col(stateage.clone(), "state")
                .x_set_col("population")
                .series_col("state")
                .transform(Normalize::x(NormalizeBasis::Sum))
                .transform(Group::y().x1_out(Reduce::Min).x2_out(Reduce::Max))
                .sort_domain(SortDomain::y().by_x1()),
        )
        .layer(
            xy(Scatter::from_data(stateage.clone()))
                .fill_col("age")
                .tip_title_col("age"),
        )
        .layer(
            Text::from_data(stateage)
                .x_col("population")
                .y_col("state")
                .series_col("state")
                .transform(Normalize::x(NormalizeBasis::Sum))
                .transform(Select::min_x().by("state"))
                .anchor(TextAnchor::End)
                .dx(-6.)
                .text_col("state"),
        )
}

fn e09() -> Plot {
    Plot::new()
        .grid(true)
        .x_axis(Axis::new().label("Body mass (g)"))
        .y_axis(Axis::new().label("Flipper length (mm)"))
        .symbol_scale(SymbolScale::new().legend(true))
        .layer(
            Scatter::cols(data::penguins(), "body_mass_g", "flipper_length_mm")
                .stroke_col("species")
                .symbol_col("species"),
        )
}

fn e10() -> Plot {
    Scatter::x(
        [
            "circle", "cross", "diamond", "square", "star", "triangle", "wye",
        ],
        |&s| s,
    )
    .fill(Color::Current)
    .symbol_by(|&s| s)
    .into_plot()
}

fn e11() -> Plot {
    Scatter::x(
        [
            "circle",
            "plus",
            "times",
            "triangle2",
            "asterisk",
            "square2",
            "diamond2",
        ],
        |&s| s,
    )
    .stroke(Color::Current)
    .symbol_by(|&s| s)
    .into_plot()
}

fn e12() -> Plot {
    Plot::new()
        .aspect_ratio(1.)
        .x_axis(Axis::new().label("Age (years)"))
        .y_axis(
            Axis::new()
                .grid(true)
                .label("← Women · Men →")
                .label_anchor(LabelAnchor::Center)
                .tick_format(|v: &Value| format_number("", v.as_number().unwrap_or(0.).abs())),
        )
        .layer(
            Scatter::new(
                data::congress(),
                |d| {
                    2023.
                        - d.date("birthday")
                            .map(|b| b.year() as f64)
                            .unwrap_or(f64::NAN)
                },
                |d| {
                    if d.text("gender").is_some_and(|g| g == "M") {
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

fn e13() -> Plot {
    Plot::new()
        .projection(GeoProjection::albers_usa())
        // The dot page's `statemesh` is `topojson.mesh(us, us.objects.states)`.
        .layer(Geo::shape(data::us().mesh("states", None)).stroke_opacity(0.4))
        .layer(
            Scatter::from_data(data::counties())
                .transform(GeoCentroid)
                .radius_col("population")
                .fill(Color::Current)
                .stroke(Color::WHITE)
                .stroke_width(1.),
        )
}
