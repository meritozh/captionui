//! Window transform: `transforms/window.md`.
//!
//! Gap: the library's `lineY` always draws its rows at their index along x,
//! ignoring an explicit `x` channel, so the ports that give one use `line`,
//! which is what Plot's `lineY` with an `x` draws.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "window", 1, e01),
        example("transforms", "window", 2, e02),
        example("transforms", "window", 3, e03),
        example("transforms", "window", 4, e04),
        example("transforms", "window", 5, e05),
    ]
}

/// The temperature axis the San Francisco charts share.
fn temperature_axis() -> Axis {
    Axis::new().grid(true).label("Temperature (°F)")
}

/// The daily range with each bound smoothed: `Plot.windowY(k, …)`, with the
/// docs' default `k` of 7.
fn e01() -> Plot {
    let k = 7;
    Plot::new()
        .y_axis(temperature_axis())
        .layer(Area::vertical_band_cols(data::sftemp(), "date", "low", "high").fill_opacity(0.3))
        .layer(
            Line::cols(data::sftemp(), "date", "low")
                .stroke(Color::blue())
                .transform(Window::new(k).mean().anchor(Anchor::Middle)),
        )
        .layer(
            Line::cols(data::sftemp(), "date", "high")
                .stroke(Color::red())
                .transform(Window::new(k).mean().anchor(Anchor::Middle)),
        )
}

/// `Plot.windowY({k: 28, anchor}, {x: "date", y: "high"})`, with the docs'
/// default `anchor` of `"end"`.
fn e02() -> Plot {
    Plot::new()
        .y_axis(temperature_axis())
        .layer(Line::cols(data::sftemp(), "date", "high").stroke_opacity(0.3))
        .layer(
            Line::cols(data::sftemp(), "date", "high")
                .transform(Window::new(28).mean().anchor(Anchor::End)),
        )
}

/// `Plot.windowY({k: 28, anchor: "end", strict}, {x: "date", y: "low"})`,
/// with the docs' default `strict` of `true`.
fn e03() -> Plot {
    Plot::new()
        .y_axis(temperature_axis())
        .layer(Line::cols(data::sftemp(), "date", "low").stroke_opacity(0.3))
        .layer(
            Line::cols(data::sftemp(), "date", "low")
                .transform(Window::new(28).mean().anchor(Anchor::End).strict(true)),
        )
}

/// The 28-day minimum, maximum and median of the lows.
fn e04() -> Plot {
    let smoothed = |reducer: WindowReducer, stroke: Option<Color>| {
        let line = Line::cols(data::sftemp(), "date", "low")
            .transform(Window::new(28).reducer(reducer).anchor(Anchor::Middle));
        match stroke {
            Some(color) => line.stroke(color),
            None => line,
        }
    };
    Plot::new()
        .y_axis(temperature_axis())
        .layer(Line::cols(data::sftemp(), "date", "low").stroke_opacity(0.3))
        .layer(smoothed(WindowReducer::Min, Some(Color::blue())))
        .layer(smoothed(WindowReducer::Max, Some(Color::red())))
        .layer(smoothed(WindowReducer::Median, None))
}

/// Each metro division's unemployment, colored by its month-over-month
/// change: `Plot.map({stroke: Plot.window({k: 2, reduce: "difference"})}, {…, z: "division", stroke: "unemployment"})`.
fn e05() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .color_scale(ColorScale::new().scheme(Scheme::BuYlRd).domain(-0.5..=0.5))
        .layer(Rule::y(0.))
        .layer(
            Line::cols(data::bls_metro_unemployment(), "date", "unemployment")
                .series_col("division")
                .stroke_col("unemployment")
                .transform(Map::channel(
                    "stroke",
                    Mapper::window(2, WindowReducer::Difference),
                )),
        )
}
