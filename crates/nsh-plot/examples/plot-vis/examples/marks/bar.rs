//! Bar mark: `marks/bar.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    (1..=9)
        .map(|i| {
            example(
                "marks",
                "bar",
                i,
                [e01, e02, e03, e04, e05, e06, e07, e08, e09][i - 1],
            )
        })
        .collect()
}

/// `Plot.barY(alphabet, {x: "letter", y: "frequency"}).plot()`
fn e01() -> Plot {
    Bar::vertical_cols(data::alphabet(), "letter", "frequency").into_plot()
}

/// `Plot.barY(alphabet, {x: "letter", y: "frequency", sort: {x: "-y"}}).plot()`
fn e02() -> Plot {
    Bar::vertical_cols(data::alphabet(), "letter", "frequency")
        .sort_domain(SortDomain::x().by_y().desc())
        .into_plot()
}

fn e03() -> Plot {
    Plot::new()
        .margin_left(60.)
        .x_axis(Axis::new().label("Frequency"))
        .y_axis(Axis::new().no_label())
        .color_scale(ColorScale::new().legend(true))
        .layer(
            Bar::horizontal_y_col(data::penguins(), "species")
                .x_by(|_| 1.)
                .inset(0.5)
                .fill_col("body_mass_g")
                .sort_col("body_mass_g"),
        )
        .layer(Rule::x(0.))
}

fn e04() -> Plot {
    Plot::new()
        .margin_left(130.)
        .no_axes()
        .x_axis(
            Axis::new()
                .anchor(AxisAnchor::Top)
                .grid(true)
                .tick_format(|v: &Value| {
                    let x = v.as_number().unwrap_or(0.);
                    if x < 0. {
                        format!("{} BC", -x)
                    } else {
                        format!("{x} AD")
                    }
                }),
        )
        .layer(
            Bar::horizontal_y_col(data::civilizations(), "civilization")
                .x1_col("start")
                .x2_col("end")
                .sort_domain(SortDomain::y().by_x1()),
        )
        .layer(
            Text::cols(data::civilizations(), "start", "civilization", "civilization")
                .anchor(TextAnchor::End)
                .dx(-3.),
        )
}

fn e05() -> Plot {
    let change = |d: &Row| (d.num("2019") - d.num("2010")) / d.num("2010");
    Plot::new()
        .no_labels()
        .x_axis(
            Axis::new()
                .anchor(AxisAnchor::Top)
                .label("← decrease · Change in population, 2010–2019 (%) · increase →")
                .label_anchor(LabelAnchor::Center)
                .tick_format("+")
                .percent(true),
        )
        .color_scale(ColorScale::ordinal(Scheme::PiYG))
        .layer(
            Bar::horizontal_y_col(data::us_state_population(), "State")
                .x_by(change)
                .fill_by(move |d| change(d).signum())
                .sort_domain(SortDomain::y().by_x()),
        )
        .layer(GridMark::x().stroke(Color::WHITE).stroke_opacity(0.5))
        .layer(AxisMark::y().at_x(0.))
        .layer(Rule::x(0.))
}

fn e06() -> Plot {
    let timeseries = Dataset::new(
        [
            (2014., 7295.290765),
            (2015., 7379.797139),
            (2016., 7464.022049),
            (2017., 7547.858925),
            (2019., 7713.468100),
            (2020., 7794.798739),
        ]
        .map(|(year, population)| {
            Row::empty()
                .with("year", Value::Number(year))
                .with("population", Value::Number(population))
        }),
    );
    Bar::vertical_cols(timeseries, "year", "population")
        .into_plot()
        .x_axis(Axis::new().tick_format("").interval(1.))
}

fn e07() -> Plot {
    Plot::new()
        .x_axis(Axis::new().round(true).tick_format("d"))
        .color_scale(ColorScale::sequential(Scheme::BuRd))
        .layer(
            Bar::horizontal_data(data::hadcrut())
                .x_col("year")
                .fill_col("anomaly")
                .interval(Interval::Step(1.))
                .inset(0.),
        )
}

fn e08() -> Plot {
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

fn e09() -> Plot {
    Plot::new()
        .margin_left(60.)
        .margin_right(60.)
        .no_labels()
        .x_axis(Axis::new().label("Frequency"))
        .y_axis(Axis::new().padding(0.))
        .layer(
            Bar::horizontal_y_col(data::penguins(), "sex")
                .facet_y_col("island")
                .x_by(|_| 1.)
                .inset(0.5),
        )
        .layer(Rule::x(0.))
}
