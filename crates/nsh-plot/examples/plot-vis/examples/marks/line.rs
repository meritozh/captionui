//! Line mark: `marks/line.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "line", 1, e01),
        example("marks", "line", 2, e02),
        example("marks", "line", 3, e03),
        example("marks", "line", 4, e04),
        example("marks", "line", 5, e05),
        example("marks", "line", 6, e06),
        example("marks", "line", 7, e07),
        example("marks", "line", 8, e08),
        example("marks", "line", 9, e09),
        example("marks", "line", 10, e10),
        example("marks", "line", 11, e11),
        example("marks", "line", 12, e12),
        example("marks", "line", 13, e13),
        example("marks", "line", 14, e14),
        example("marks", "line", 15, e15),
        example("marks", "line", 16, e16),
        example("marks", "line", 17, e17),
        example("marks", "line", 18, e18),
    ]
}

/// The docs' `stocks`: AAPL, AMZN, GOOG and IBM's daily prices, each row
/// tagged with its `Symbol`.
fn stocks() -> Dataset {
    [
        ("AAPL", data::aapl()),
        ("AMZN", data::amzn()),
        ("GOOG", data::goog()),
        ("IBM", data::ibm()),
    ]
    .into_iter()
    .flat_map(|(symbol, data)| {
        data.rows()
            .iter()
            .map(|row| row.clone().with("Symbol", symbol))
            .collect::<Vec<_>>()
    })
    .collect()
}

/// The docs' `beagle`: `[lon, lat]` rows read with `d3.csvParseRows`, plus
/// each row's index for `(d, i) => i`.
fn beagle() -> Dataset {
    let rows = nsh_plot::io::rows(&data::text("beagle.csv"), b',');
    Dataset::new(rows.into_iter().enumerate().filter_map(|(i, row)| {
        let lon = row.first()?.parse::<f64>().ok()?;
        let lat = row.get(1)?.parse::<f64>().ok()?;
        Some(
            Row::empty()
                .with("0", lon)
                .with("1", lat)
                .with("i", i as f64),
        )
    }))
}

/// `d3.shuffle(data.slice())`, seeded so the port draws the same tangle every
/// time.
fn shuffled(data: Dataset, seed: u64) -> Dataset {
    let mut rows = data.rows().to_vec();
    let mut state = seed.max(1);
    for i in (1..rows.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        rows.swap(i, (state % (i as u64 + 1)) as usize);
    }
    Dataset::new(rows)
}

/// The month of a row's `Date`, from zero: `d.Date.getUTCMonth()`.
fn month(d: &Row) -> u32 {
    d.date("Date").map_or(0, |date| date.month0())
}

/// `Plot.line(aapl, {x: "Date", y: "Close"}).plot({y: {grid: true}})`
fn e01() -> Plot {
    Line::cols(data::aapl(), "Date", "Close")
        .into_plot()
        .y_axis(Axis::new().grid(true))
}

/// `Plot.line(aapl.map((d) => [d.Date, d.Close])).plot()`
fn e02() -> Plot {
    let pairs = data::aapl()
        .rows()
        .iter()
        .map(|d| [d.value("Date"), d.value("Close")])
        .collect::<Vec<_>>();
    Line::from_data(Dataset::tuples(pairs)).into_plot()
}

/// `Plot.lineY(d3.cumsum({length: 600}, d3.randomNormal())).plot()`
fn e03() -> Plot {
    let mut normal = data::random_normal(3);
    let mut sum = 0.;
    let walk: Vec<f64> = (0..600)
        .map(|_| {
            sum += normal();
            sum
        })
        .collect();
    Line::from_values(walk).into_plot()
}

/// `Plot.lineY(d3.shuffle(aapl.slice()), {x: "Date", y: "Close"}).plot() // 🌶️`
fn e04() -> Plot {
    Line::y_cols(shuffled(data::aapl(), 42), "Date", "Close").into_plot()
}

/// `Plot.lineY(d3.shuffle(aapl.slice()), {x: "Date", y: "Close", sort: "Date"}).plot()`
fn e05() -> Plot {
    Line::y_cols(shuffled(data::aapl(), 42), "Date", "Close")
        .sort_col("Date")
        .into_plot()
}

fn e06() -> Plot {
    Plot::new()
        .x_axis(Axis::new().label("Distance from stage start (km)"))
        .y_axis(Axis::new().label("Elevation (m)").grid(true))
        .layer(Rule::y(0.))
        .layer(Line::cols(data::tdf(), "distance", "elevation"))
}

fn e07() -> Plot {
    Plot::new()
        .inset(10.)
        .grid(true)
        .x_axis(Axis::new().label("Miles driven (per person-year)"))
        .y_axis(Axis::new().label("Cost of gasoline ($ per gallon)"))
        .layer(
            Line::cols(data::driving(), "miles", "gas")
                .curve(Curve::CatmullRom)
                .marker(Marker::CircleFill),
        )
        .layer(
            Text::from_data(data::driving())
                .filter(|d| d.num("year") as i64 % 5 == 0)
                .x_col("miles")
                .y_col("gas")
                .text_by(|d| format!("{}", d.num("year")))
                .dy(-8.),
        )
}

fn e08() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true).label("Unemployment (%)"))
        .layer(Rule::y(0.))
        .layer(
            Line::cols(data::bls_metro_unemployment(), "date", "unemployment")
                .series_col("division"),
        )
}

fn e09() -> Plot {
    Plot::new()
        .y_axis(
            Axis::log()
                .grid(true)
                .label("Change in price (%)")
                .tick_format(|v: &Value| {
                    let x = v.as_number().unwrap_or(1.);
                    format!("{:+}", ((x - 1.) * 100.).round() as i64)
                }),
        )
        .layer(Rule::y(1.))
        .layer(
            Line::cols(stocks(), "Date", "Close")
                .stroke_col("Symbol")
                .transform(Normalize::y(NormalizeBasis::First)),
        )
        .layer(
            Text::cols(stocks(), "Date", "Close", "Symbol")
                .series_col("Symbol")
                .anchor(TextAnchor::Start)
                .dx(3.)
                .transform(Normalize::y(NormalizeBasis::First))
                .transform(Select::last().by("Symbol")),
        )
}

fn e10() -> Plot {
    Plot::new()
        .x_axis(Axis::new().no_label())
        .y_axis(Axis::new().grid(true).label("Unemployment (%)"))
        .layer(Rule::y(0.))
        .layer(
            Line::cols(data::bls_metro_unemployment(), "date", "unemployment")
                .series_col("division")
                .stroke_col("unemployment"),
        )
}

/// `Plot.lineY(aapl, {x: "Date", y: "Close", stroke: "Close"}).plot({y: {grid: true}})`
fn e11() -> Plot {
    Line::y_cols(data::aapl(), "Date", "Close")
        .stroke_col("Close")
        .into_plot()
        .y_axis(Axis::new().grid(true))
}

fn e12() -> Plot {
    let michigan = |d: &Row| d.text("division").is_some_and(|s| s.contains(", MI "));
    // `sort: {channel: "stroke"}`: draw the highlighted (true) series last.
    let mut rows = data::bls_metro_unemployment().rows().to_vec();
    rows.sort_by_key(|d| michigan(d));
    Plot::new()
        .y_axis(Axis::new().grid(true).label("Unemployment (%)"))
        .color_scale(
            ColorScale::new()
                .domain([false, true])
                .colors([Color::hex(0xcccccc), Color::red()]),
        )
        .layer(Rule::y(0.))
        .layer(
            Line::cols(Dataset::new(rows), "date", "unemployment")
                .series_col("division")
                .stroke_by(move |d| michigan(d)),
        )
}

fn e13() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true).label("Temperature (°F)"))
        .layer(
            Line::cols(data::sftemp(), "date", "low")
                .stroke(Color::hex(0x4e79a7))
                .transform(Window::new(14).mean().anchor(Anchor::Middle)),
        )
        .layer(
            Line::cols(data::sftemp(), "date", "high")
                .stroke(Color::hex(0xe15759))
                .transform(Window::new(14).mean().anchor(Anchor::Middle)),
        )
        .layer(Rule::y(32.)) // freezing
}

fn e14() -> Plot {
    Plot::new().y_axis(Axis::new().grid(true)).layer(
        Line::y_x_col(data::aapl(), "Date").y_by(|d| {
            if month(d) < 3 {
                f64::NAN
            } else {
                d.num("Close")
            }
        }),
    )
}

fn e15() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(
            Line::y_cols(data::aapl(), "Date", "Close")
                .filter(|d| month(d) >= 3)
                .stroke_opacity(0.3),
        )
        .layer(Line::y_x_col(data::aapl(), "Date").y_by(|d| {
            if month(d) < 3 {
                f64::NAN
            } else {
                d.num("Close")
            }
        }))
}

fn e16() -> Plot {
    let (stateage, ages) = data::stateage();
    Plot::new()
        .x_axis(
            Axis::new()
                .domain(ages) // in age order
                .label("Age range (years)")
                .label_anchor(LabelAnchor::End)
                .label_arrow(true),
        )
        .y_axis(Axis::new().label("Population (%)").percent(true).grid(true))
        .layer(Rule::y(0.))
        .layer(
            Line::cols(stateage, "age", "population")
                .series_col("state")
                .stroke_width(1.)
                .transform(Normalize::y(NormalizeBasis::Sum)),
        )
}

fn e17() -> Plot {
    Plot::new()
        .projection("equirectangular")
        .layer(Geo::shape(data::land())) // MultiPolygon
        .layer(Line::from_data(beagle()).stroke(Color::red())) // [[lon, lat], …]
        .layer(Geo::shape(Geometry::Point([-0.13, 51.5])).fill(Color::red())) // London
}

fn e18() -> Plot {
    Plot::new()
        .projection("equirectangular")
        .layer(Geo::shape(data::land()))
        .layer(Line::from_data(beagle()).stroke_col("i"))
}
