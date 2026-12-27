//! Interval transform: `transforms/interval.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "interval", 1, e01),
        example("transforms", "interval", 2, e02),
        example("transforms", "interval", 3, e03),
    ]
}

/// `aapl.slice(-40)`: the last forty trading days.
fn last_40() -> Dataset {
    let aapl = data::aapl();
    let rows = aapl.rows();
    Dataset::new(rows[rows.len().saturating_sub(40)..].iter().cloned())
}

/// The docs' `y: {transform: (d) => d / 1e6, label: …}`: the volume in
/// millions.
fn millions(y: Axis) -> Axis {
    y.transform(|d| d / 1e6)
        .label("Daily trade volume (millions)")
}

/// `Plot.barY(aapl.slice(-40), {x: "Date", y: "Volume"})` on a band x.
fn e01() -> Plot {
    Plot::new()
        .margin_bottom(80.)
        .x_axis(Axis::band())
        .y_axis(millions(Axis::new()))
        .layer(Bar::vertical_cols(last_40(), "Date", "Volume"))
        .layer(Rule::y(0.))
}

/// `Plot.rectY(aapl.slice(-40), {x: "Date", interval: "day", y: "Volume"})`
fn e02() -> Plot {
    Plot::new()
        .y_axis(millions(Axis::new().grid(true)))
        .layer(Rect::vertical_cols(last_40(), "Date", "Volume").interval(Interval::Day))
        .layer(Rule::y(0.))
}

/// `Plot.barY(aapl.slice(-40), {x: "Date", y: "Volume", interval: 5e6})`
///
/// Gap: an interval on a bar's value channel (bucketing `y` into
/// `[floor, floor + 5e6)` bars) is missing, as the library's interval
/// buckets the x channel; the port computes each bucket's `y1` and `y2`.
fn e03() -> Plot {
    let floor = |d: &Row| (d.num("Volume") / 5e6).floor() * 5e6;
    Plot::new()
        .margin_bottom(80.)
        .x_axis(Axis::band())
        .y_axis(millions(Axis::new().grid(true)))
        .layer(
            Bar::vertical_x_col(last_40(), "Date")
                .y1(floor)
                .y2(move |d| floor(d) + 5e6),
        )
        .layer(Rule::y(0.))
}
