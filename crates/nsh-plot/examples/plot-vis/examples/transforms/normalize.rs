//! Normalize transform: `transforms/normalize.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "normalize", 1, e01),
        Example {
            height: 680.,
            ..example("transforms", "normalize", 2, e02)
        },
    ]
}

/// The docs' `stocks`: AAPL, AMZN, GOOG and IBM, each row tagged with its
/// `Symbol`.
pub fn stocks() -> Dataset {
    let sets = [
        ("AAPL", data::aapl()),
        ("AMZN", data::amzn()),
        ("GOOG", data::goog()),
        ("IBM", data::ibm()),
    ];
    Dataset::new(sets.into_iter().flat_map(|(symbol, data)| {
        data.rows()
            .iter()
            .map(|d| d.clone().with("Symbol", Value::text(symbol)))
            .collect::<Vec<_>>()
    }))
}

/// `Plot.line(stocks, Plot.normalizeY({x: "Date", y: "Close", stroke: "Symbol"}))`
/// with each series labelled at its end.
fn e01() -> Plot {
    let stocks = stocks();
    Plot::new()
        .y_axis(
            Axis::log()
                .grid(true)
                .label("Change in price (%)")
                .tick_format(|v: &Value| {
                    let x = v.as_number().unwrap_or(1.);
                    format_number("+d", (x - 1.) * 100.)
                }),
        )
        .layer(Rule::y(1.))
        .layer(
            Line::cols(stocks.clone(), "Date", "Close")
                .stroke_col("Symbol")
                .transform(Normalize::y(NormalizeBasis::First)),
        )
        .layer(
            Text::cols(stocks, "Date", "Close", "Symbol")
                .series_col("Symbol")
                .anchor(TextAnchor::Start)
                .dx(3.)
                .transform(Normalize::y(NormalizeBasis::First))
                .transform(Select::last().by("Symbol")),
        )
}

/// Each state's population by age, as a share of the state's total.
fn e02() -> Plot {
    let (stateage, ages) = data::stateage();
    Plot::new()
        .height(660.)
        .grid(true)
        .y_axis(Axis::new().hidden())
        .x_axis(
            Axis::new()
                .anchor(AxisAnchor::Top)
                .label("Population (%)")
                .percent(true),
        )
        .color_scale(
            ColorScale::new()
                .scheme(Scheme::Spectral)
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
                .sort_domain(SortDomain::y().by_x1().asc()),
        )
        .layer(
            Scatter::cols(stateage.clone(), "population", "state")
                .series_col("state")
                .fill_col("age")
                .tip_title_col("age")
                .transform(Normalize::x(NormalizeBasis::Sum)),
        )
        .layer(
            Text::cols(stateage, "population", "state", "state")
                .series_col("state")
                .anchor(TextAnchor::End)
                .dx(-6.)
                .transform(Normalize::x(NormalizeBasis::Sum))
                .transform(Select::min_x().by("state")),
        )
}
