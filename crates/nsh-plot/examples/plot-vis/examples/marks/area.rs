//! Area mark: `marks/area.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "area", 1, e01),
        example("marks", "area", 2, e02),
        example("marks", "area", 3, e03),
        example("marks", "area", 4, e04),
        example("marks", "area", 5, e05),
        example("marks", "area", 6, e06),
        example("marks", "area", 7, e07),
        example("marks", "area", 8, e08),
        example("marks", "area", 9, e09),
        example("marks", "area", 10, e10),
        example("marks", "area", 11, e11),
        example("marks", "area", 12, e12),
        example("marks", "area", 13, e13),
        example("marks", "area", 14, e14),
        Example {
            height: 740.,
            ..example("marks", "area", 15, e15)
        },
        Example {
            height: 740.,
            ..example("marks", "area", 16, e16)
        },
    ]
}

/// The month of a datum's `Date`, from zero: `d.Date.getUTCMonth()`.
fn month(d: &Row) -> u32 {
    d.date("Date").map(|date| date.month0()).unwrap_or(0)
}

/// `(d) => d.Date.getUTCMonth() < 3 ? NaN : d.Close`
fn close_after_march(d: &Row) -> f64 {
    if month(d) < 3 {
        f64::NAN
    } else {
        d.num("Close")
    }
}

/// `d3.shuffle(aapl.slice())`, seeded so the snapshot is stable.
fn shuffled_aapl() -> Dataset {
    let mut rows: Vec<Row> = data::aapl().into_iter().collect();
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for i in (1..rows.len()).rev() {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let j = (state.wrapping_mul(0x2545_F491_4F6C_DD1D) % (i as u64 + 1)) as usize;
        rows.swap(i, j);
    }
    Dataset::new(rows)
}

/// The docs' `y: {transform: (d) => d / 1000, label: …}`.
fn thousands() -> Axis {
    Axis::new()
        .transform(|d| d / 1000.)
        .label("Unemployed (thousands)")
}

/// `Plot.areaY(aapl, {x: "Date", y: "Close"}).plot()`
fn e01() -> Plot {
    Area::vertical_cols(data::aapl(), "Date", "Close").into_plot()
}

fn e02() -> Plot {
    // `line: true` strokes the topline: drawn here as a lineY over the area.
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(Area::vertical_cols(data::aapl(), "Date", "Close").fill_opacity(0.3))
        .layer(Line::y_cols(data::aapl(), "Date", "Close"))
        .layer(Rule::y(0.))
}

/// `Plot.areaY(d3.cumsum({length: 600}, d3.randomNormal())).plot()`
fn e03() -> Plot {
    let mut normal = data::random_normal(42);
    let mut sum = 0.;
    // Plot's areaY defaults x to the index and y to the value; the port
    // spells both out over [index, value] tuples.
    let walk = Dataset::tuples((0..600).map(|i| {
        sum += normal();
        [i as f64, sum]
    }));
    Area::vertical_cols(walk, "0", "1").into_plot().no_labels()
}

/// `Plot.areaY(d3.shuffle(aapl.slice()), {x: "Date", y: "Close"}).plot()`
fn e04() -> Plot {
    Area::vertical_cols(shuffled_aapl(), "Date", "Close").into_plot()
}

/// `Plot.areaY(d3.shuffle(aapl.slice()), {x: "Date", y: "Close", sort: "Date"}).plot()`
fn e05() -> Plot {
    Area::vertical_cols(shuffled_aapl(), "Date", "Close")
        .sort_col("Date")
        .into_plot()
}

fn e06() -> Plot {
    Plot::new()
        .y_axis(Axis::new().label("Temperature (°F)").grid(true))
        .layer(Area::vertical_band_cols(data::sftemp(), "date", "low", "high"))
}

fn e07() -> Plot {
    Plot::new()
        .x_axis(Axis::new().no_label())
        .y_axis(Axis::new().grid(true).reverse(true))
        .layer(Area::vertical_cols(data::aapl(), "Date", "Close").fill_opacity(0.3))
        .layer(Line::y_cols(data::aapl(), "Date", "Close"))
        .layer(Rule::y(0.))
}

fn e08() -> Plot {
    Plot::new()
        .x_axis(Axis::new().grid(true))
        .layer(Area::horizontal_cols(data::aapl(), "Close", "Date").fill_opacity(0.3))
        .layer(Line::x_cols(data::aapl(), "Close", "Date"))
        .layer(Rule::x(0.))
}

fn e09() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(
            Area::vertical(data::aapl(), |d| d.value("Date"), close_after_march)
                .x_col("Date")
                .fill_opacity(0.3),
        )
        .layer(Line::y_x_col(data::aapl(), "Date").y_by(close_after_march))
        .layer(Rule::y(0.))
}

fn e10() -> Plot {
    // `filter: (d) => d.Date.getUTCMonth() >= 3`, applied to the data.
    let filtered: Dataset = data::aapl().into_iter().filter(|d| month(d) >= 3).collect();
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(Area::vertical_cols(filtered, "Date", "Close").fill_opacity(0.3))
        .layer(Line::y_x_col(data::aapl(), "Date").y_by(close_after_march))
        .layer(Rule::y(0.))
}

fn e11() -> Plot {
    Plot::new()
        .y_axis(thousands())
        .layer(
            Area::vertical_cols(data::bls_industry_unemployment(), "date", "unemployed")
                .fill_col("industry"),
        )
        .layer(Rule::y(0.))
}

fn e12() -> Plot {
    Plot::new().y_axis(thousands()).layer(
        Area::vertical_cols(data::bls_industry_unemployment(), "date", "unemployed")
            .fill_col("industry")
            .transform(Stack::y().offset(Offset::Wiggle)),
    )
}

fn e13() -> Plot {
    Plot::new()
        .layer(
            Area::vertical_x_col(data::bls_industry_unemployment(), "date")
                .y2_col("unemployed")
                .series_col("industry")
                .fill_opacity(0.1),
        )
        .layer(
            Line::y_cols(data::bls_industry_unemployment(), "date", "unemployed")
                .series_col("industry")
                .stroke_width(1.),
        )
}

fn e14() -> Plot {
    Plot::new()
        .color_scale(ColorScale::log().legend(true))
        .layer(
            Area::vertical_cols(data::aapl(), "Date", "Close")
                .fill_col("Volume")
                .series_by(|_| Value::Null),
        )
        .layer(Rule::y(0.))
}

fn e15() -> Plot {
    let industries = data::bls_industry_unemployment();
    Plot::new()
        .height(720.)
        .no_axes()
        .layer(
            Area::vertical_cols(industries.clone(), "date", "unemployed")
                .facet_y_col("industry"),
        )
        .layer(
            Text::from_data(industries)
                .text_col("industry")
                .facet_y_col("industry")
                .transform(Select::first().by("industry"))
                .frame_anchor(FrameAnchor::TopLeft)
                .dx(6.)
                .dy(6.),
        )
        .layer(Frame::new())
}

fn e16() -> Plot {
    let industries = data::bls_industry_unemployment();
    let bands = 7;
    let max = industries
        .rows()
        .iter()
        .map(|d| d.num("unemployed"))
        .fold(f64::NEG_INFINITY, f64::max);
    let step = max / bands as f64;
    // `facet: {data: industries, y: "industry"}` facets every mark drawn
    // from the facet data; the port names the facet on each mark instead.
    let mut plot = Plot::new()
        .height(720.)
        .no_axes()
        .y_axis(Axis::new().domain(0.0..=step))
        .color_scale(ColorScale::sequential(Scheme::YlGnBu));
    for i in 0..bands {
        let offset = i as f64 * step;
        plot = plot.layer(
            Area::vertical(industries.clone(), |d| d.value("date"), move |d| {
                d.num("unemployed") - offset
            })
            .x_col("date")
            .facet_y_col("industry")
            .fill_by(move |_| i as f64)
            .clip(true),
        );
    }
    plot.layer(
        Text::from_data(industries)
            .text_col("industry")
            .facet_y_col("industry")
            .transform(Select::first().by("industry"))
            .frame_anchor(FrameAnchor::TopLeft)
            .dx(6.)
            .dy(6.),
    )
    .layer(Frame::new())
}
