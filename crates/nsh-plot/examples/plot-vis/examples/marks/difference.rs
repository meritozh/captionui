//! Difference mark <VersionBadge version="0.6.12" pr="1896" />: `marks/difference.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "difference", 1, e01),
        example("marks", "difference", 2, e02),
        example("marks", "difference", 3, e03),
        example("marks", "difference", 4, e04),
        example("marks", "difference", 5, e05),
    ]
}

/// The docs' `temperature`: the 2020 rows of the San Francisco and San Jose
/// temperatures.
fn temperature() -> Dataset {
    data::sf_sj_temperatures()
        .rows()
        .iter()
        .filter(|row| {
            row.value("date")
                .as_date()
                .is_some_and(|date| date.year() == 2020)
        })
        .cloned()
        .collect()
}

fn e01() -> Plot {
    Difference::vertical_single_cols(data::gistemp(), "Date", "Anomaly")
        .positive_fill(Color::red())
        .negative_fill(Color::blue())
        .tip(Tip::auto())
        .into_plot()
        .y_axis(Axis::new().grid(true))
}

fn e02() -> Plot {
    Difference::vertical_single_cols(data::gistemp(), "Date", "Anomaly")
        .positive_fill(Color::red())
        .negative_fill(Color::blue())
        .transform(Window::new(12 * 2).mean().anchor(Anchor::Middle))
        .tip(Tip::auto())
        .into_plot()
        .y_axis(Axis::new().grid(true))
}

fn e03() -> Plot {
    Plot::new()
        .x_axis(Axis::new().tick_format("%b"))
        .y_axis(Axis::new().grid(true).label("Travelers"))
        .layer(
            AxisMark::y()
                .label("Travelers per day (thousands, 2020 vs. 2019)")
                .tick_format(|v: &Value| format_number(",", v.as_number().unwrap_or(0.) / 1000.)),
        )
        .layer(Rule::y(0.))
        .layer(
            Difference::vertical_cols(data::tsa(), "Date", "2019", "2020")
                .tip(Tip::auto())
                .tip_format("x", "%B %-d"),
        )
}

fn e04() -> Plot {
    // Plot.windowY(14, Plot.groupX({y1: find SJ, y2: find SF}, {x: "date",
    // y: "tmin"})): the mark's window runs before its grouping, so the
    // grouping (one row per date with each station's `tmin`) and then the
    // 14-day centred mean over y1 and y2 are spelled out; `tip: true` has no
    // port.
    let mut days: std::collections::BTreeMap<Value, (Value, Value)> = Default::default();
    for d in temperature().rows() {
        let entry = days
            .entry(d.value("date"))
            .or_insert((Value::Null, Value::Null));
        match d.text("station").as_ref().map(|s| s.as_ref()) {
            Some("SJ") if entry.0.is_null() => entry.0 = d.value("tmin"),
            Some("SF") if entry.1.is_null() => entry.1 = d.value("tmin"),
            _ => {}
        }
    }
    let grouped: Dataset = days
        .into_iter()
        .map(|(date, (sj, sf))| {
            Row::empty()
                .with("date", date)
                .with("SJ", sj)
                .with("SF", sf)
        })
        .collect();
    let smooth = |data: &Dataset, field: &str| {
        nsh_plot::transform::window(data, field, 14, WindowReducer::Mean, Anchor::Middle)
    };
    let smoothed = smooth(&smooth(&grouped, "SJ"), "SF");
    Plot::new()
        .x_axis(Axis::new().tick_format("%b"))
        .y_axis(Axis::new().grid(true).label("tmin"))
        .layer(Rule::y(32.))
        .layer(Difference::vertical_cols(smoothed, "date", "SJ", "SF").tip(Tip::auto()))
}

fn e05() -> Plot {
    // Plot.shiftX("+1 year", {x: "Date", y: "Close"}) yields x1 = Date + 1
    // year and x2 = Date, and promotes the x domain [first + 1 year, last].
    let aapl = data::aapl();
    let year_later = |value: &Value| match value {
        Value::Date(date) => date
            .checked_add_months(chrono::Months::new(12))
            .map_or(Value::Null, Value::Date),
        _ => Value::Null,
    };
    let dates: Vec<Value> = aapl.rows().iter().map(|d| d.value("Date")).collect();
    let first = dates.iter().filter(|d| !d.is_null()).min().cloned();
    let last = dates.iter().filter(|d| !d.is_null()).max().cloned();
    let domain: Vec<Value> = first
        .map(|first| year_later(&first))
        .into_iter()
        .chain(last)
        .collect();
    Difference::vertical_single_cols(aapl, "Date", "Close")
        .transform(Shift::x(ShiftInterval::Years(1)))
        .into_plot()
        .x_axis(Axis::new().domain(domain))
        .y_axis(Axis::new().grid(true))
}
