//! Bollinger mark: `marks/bollinger.md`.

use chrono::NaiveDate;

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "bollinger", 1, e01),
        example("marks", "bollinger", 2, e02),
        example("marks", "bollinger", 3, e03),
        example("marks", "bollinger", 4, e04),
        example("marks", "bollinger", 5, e05),
    ]
}

/// The docs' `n` and `k` inputs, at their defaults.
const N: usize = 20;
const K: f32 = 2.;

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("a valid date")
}

/// `Plot.bollingerY(aapl, {x: "Date", y: "Close", n, k}).plot()`
fn e01() -> Plot {
    Bollinger::y_cols(data::aapl(), "Date", "Close")
        .window(N)
        .std_dev(K)
        .into_plot()
}

/// `Plot.mapY(Plot.bollinger({n: 20, k: ±2}), {x: "Date", y: "Close"})`:
/// each close replaced by the band's edge.
fn e02() -> Plot {
    Plot::new()
        .layer(
            Line::y_cols(data::aapl(), "Date", "Close")
                .transform(Map::y(Mapper::bollinger(20, -2.)))
                .stroke(Color::red()),
        )
        .layer(
            Line::y_cols(data::aapl(), "Date", "Close")
                .transform(Map::y(Mapper::bollinger(20, 2.)))
                .stroke(Color::green()),
        )
        .layer(Line::y_cols(data::aapl(), "Date", "Close"))
}

fn e03() -> Plot {
    Plot::new()
        .x_axis(Axis::new().domain(date(2014, 1, 1)..=date(2014, 6, 1)))
        .y_axis(Axis::new().domain(68.0..=92.0).grid(true))
        .color_scale(
            ColorScale::new()
                .domain([-1., 0., 1.])
                .colors([Color::red(), Color::BLACK, Color::green()]),
        )
        .layer(
            Bollinger::y_cols(data::aapl(), "Date", "Close")
                .stroke(Color::none())
                .clip(true),
        )
        .layer(
            Rule::x_col(data::aapl(), "Date")
                .y1_col("Low")
                .y2_col("High")
                .stroke_width(1.)
                .clip(true),
        )
        .layer(
            Rule::x_col(data::aapl(), "Date")
                .y1_col("Open")
                .y2_col("Close")
                .stroke_width(3.)
                .stroke_by(|d| {
                    let change = d.num("Close") - d.num("Open");
                    if change == 0. { 0. } else { change.signum() }
                })
                .clip(true),
        )
}

/// `Plot.bollingerX(aapl, {y: "Date", x: "Close"}).plot()`
fn e04() -> Plot {
    Bollinger::x_cols(data::aapl(), "Close", "Date").into_plot()
}

/// `Plot.bollingerY(aapl.map((d) => d.Close)).plot()`
fn e05() -> Plot {
    // Plot's bollingerY defaults x to the index and y to the value; the port
    // spells both out over [index, close] tuples.
    let closes = Dataset::tuples(
        data::aapl()
            .rows()
            .iter()
            .enumerate()
            .map(|(i, d)| [i as f64, d.num("Close")]),
    );
    Bollinger::y_cols(closes, "0", "1").into_plot().no_labels()
}
