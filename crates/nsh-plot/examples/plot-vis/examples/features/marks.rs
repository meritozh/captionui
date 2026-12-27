//! Marks: `features/marks.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    let builds: [fn() -> Plot; 24] = [
        e01, e02, e03, e04, e05, e06, e07, e08, e09, e10, e11, e12, e13, e14, e15, e16, e17, e18,
        e19, e20, e21, e22, e23, e24,
    ];
    builds
        .into_iter()
        .enumerate()
        .map(|(i, build)| example("features", "marks", i + 1, build))
        .collect()
}

/// The page's `linedata`: two sensors' readings by hour.
fn linedata() -> Dataset {
    let rows = [
        (0., 8., "A"),
        (0., 6., "B"),
        (1., 7., "A"),
        (1., 5., "B"),
        (2., 3., "A"),
        (2., 0., "B"),
        (3., 9., "A"),
        (3., 2., "B"),
    ];
    Dataset::new(rows.into_iter().map(|(hour, value, sensor)| {
        Row::empty()
            .with("hour", Value::Number(hour))
            .with("value", Value::Number(value))
            .with("sensor", Value::text(sensor))
    }))
}

/// The page's `timeseries`: world population by year, 2018 missing.
fn timeseries() -> Dataset {
    let rows = [
        (2014., 7295.290765),
        (2015., 7379.797139),
        (2016., 7464.022049),
        (2017., 7547.858925),
        (2019., 7713.468100),
        (2020., 7794.798739),
    ];
    Dataset::new(rows.into_iter().map(|(year, population)| {
        Row::empty()
            .with("year", Value::Number(year))
            .with("population", Value::Number(population))
    }))
}

/// `Plot.dot(gistemp, {x: "Date", y: "Anomaly"}).plot()`
fn e01() -> Plot {
    Scatter::cols(data::gistemp(), "Date", "Anomaly").into_plot()
}

/// `Plot.lineY(gistemp, {x: "Date", y: "Anomaly"}).plot()`
fn e02() -> Plot {
    Line::y_cols(data::gistemp(), "Date", "Anomaly").into_plot()
}

/// `Plot.barX(alphabet, {x: "frequency", y: "letter"}).plot()`
fn e03() -> Plot {
    Bar::horizontal_cols(data::alphabet(), "frequency", "letter").into_plot()
}

fn e04() -> Plot {
    Plot::new()
        .rule_y(0.)
        .layer(Area::vertical_cols(data::aapl(), "Date", "Close").fill_opacity(0.2))
        .layer(Line::y_cols(data::aapl(), "Date", "Close"))
}

/// `[goog, aapl].map((stock) => Plot.lineY(stock, {x: "Date", y: "Close"}))`
fn e05() -> Plot {
    [data::goog(), data::aapl()]
        .into_iter()
        .fold(Plot::new(), |plot, stock| {
            plot.layer(Line::y_cols(stock, "Date", "Close"))
        })
}

/// The SVG gradient is rotated 90 degrees and sized to each bar.
fn e06() -> Plot {
    let stops = [
        (0.15, Color::purple()),
        (0.75, Color::red()),
        (1., Color::gold()),
    ];
    Plot::new()
        .layer(
            Bar::vertical_cols(data::alphabet(), "letter", "frequency").vertical_gradient(stops),
        )
        .rule_y(0.)
}

/// The page's `area` toggle starts on.
fn e07() -> Plot {
    let area = true;
    Plot::new()
        .rule_y(0.)
        .layer_opt(
            area.then(|| Area::vertical_cols(data::aapl(), "Date", "Close").fill_opacity(0.2)),
        )
        .layer(Line::y_cols(data::aapl(), "Date", "Close"))
}

fn e08() -> Plot {
    Plot::new()
        .y_axis(Axis::log().domain(30.0..=300.0).grid(true))
        .layer(Line::y_cols(data::aapl(), "Date", "Close"))
}

/// `Plot.dot(aapl, {x: "Date", y: "Close"}).plot()`
fn e09() -> Plot {
    Scatter::cols(data::aapl(), "Date", "Close").into_plot()
}

/// `Plot.lineY(aapl, {x: "Date", y: "Close"}).plot()`
fn e10() -> Plot {
    Line::y_cols(data::aapl(), "Date", "Close").into_plot()
}

/// `Plot.lineY(bls, {x: "date", y: "unemployment", z: "division"}).plot()`
fn e11() -> Plot {
    Line::y_cols(data::bls_metro_unemployment(), "date", "unemployment")
        .series_col("division")
        .into_plot()
}

/// `Plot.lineY(linedata, {x: "hour", y: "value", stroke: "sensor"}).plot()`
fn e12() -> Plot {
    Line::y_cols(linedata(), "hour", "value")
        .stroke_col("sensor")
        .into_plot()
}

fn e13() -> Plot {
    Line::y(linedata(), |d| d.value("hour"), |d| d.value("value"))
        .stroke_by(|d| d.value("sensor"))
        .into_plot()
}

/// `Plot.lineY(["please", "don’t", "do", "this"]).plot()`
fn e14() -> Plot {
    Line::from_values(["please", "don’t", "do", "this"]).into_plot()
}

fn e15() -> Plot {
    Bar::vertical_cols(timeseries(), "year", "population")
        .into_plot()
        .x_axis(Axis::new().tick_format(""))
}

fn e16() -> Plot {
    Rect::vertical_cols(timeseries(), "year", "population")
        .interval(Interval::Step(1.))
        .into_plot()
        .x_axis(Axis::new().tick_format(""))
}

fn e17() -> Plot {
    Bar::vertical_cols(timeseries(), "year", "population")
        .into_plot()
        .x_axis(Axis::new().tick_format("").interval(1.))
}

/// `Plot.dot(gistemp, {x: "Date", y: "Anomaly", fill: "red"}).plot()`
fn e18() -> Plot {
    Scatter::cols(data::gistemp(), "Date", "Anomaly")
        .fill(Color::red())
        .into_plot()
}

/// `Plot.lineY(gistemp.map((d) => d.Anomaly)).plot()`
fn e19() -> Plot {
    Line::from_values(data::gistemp().values("Anomaly")).into_plot()
}

fn e20() -> Plot {
    Bar::horizontal_cols(timeseries(), "population", "year")
        .fill(Color::purple())
        .into_plot()
        .y_axis(Axis::new().no_label().tick_format(""))
}

fn e21() -> Plot {
    Bar::horizontal_cols(timeseries(), "population", "year")
        .fill_col("year")
        .into_plot()
        .y_axis(Axis::new().no_label().tick_format(""))
}

fn e22() -> Plot {
    Bar::horizontal_cols(timeseries(), "population", "year")
        .fill_by(|d| d.num("year"))
        .into_plot()
        .y_axis(Axis::new().no_label().tick_format(""))
}

/// `fill: (d) => d.year & 1 ? "red" : "currentColor"`
fn e23() -> Plot {
    Bar::horizontal_cols(timeseries(), "population", "year")
        .fill_fn(|d| {
            if d.num("year") as i64 & 1 == 1 {
                Color::red()
            } else {
                Color::BLACK
            }
        })
        .into_plot()
        .y_axis(Axis::new().no_label().tick_format(""))
}

fn e24() -> Plot {
    Bar::horizontal_cols(timeseries(), "population", "year")
        .fill_by(|d| {
            if d.num("year") as i64 & 1 == 1 {
                "odd"
            } else {
                "even"
            }
        })
        .into_plot()
        .y_axis(Axis::new().no_label().tick_format(""))
        .color_scale(ColorScale::new().legend(true))
}

#[test]
fn each_alphabet_bar_has_the_svg_gradient() {
    use nsh_core::canvas::{CanvasOp, GradientShape, Paint};
    use nsh_core::prelude::{Percentage, px, size};

    let drawing = e06().render_drawing(size(px(640.), px(400.)), &Default::default(), 2.);
    let gradients = drawing.ops.iter().filter_map(|op| match op {
        CanvasOp::FillStyle(Paint::Gradient(gradient)) => Some(gradient),
        _ => None,
    });
    let mut count = 0;
    for gradient in gradients {
        let GradientShape::Linear { start, end } = gradient.shape else {
            panic!("expected a linear gradient");
        };
        assert_eq!(start.x, end.x);
        assert!(start.y < end.y);
        assert_eq!(
            gradient.stops,
            [
                (Percentage(0.15), nsh_core::Color(0x800080ff)),
                (Percentage(0.75), nsh_core::Color(0xff0000ff)),
                (Percentage(1.), nsh_core::Color(0xffd700ff)),
            ]
        );
        count += 1;
    }
    assert_eq!(count, 26);
}
