//! Plots: `features/plots.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    let builds: [fn() -> Plot; 8] = [e01, e02, e03, e04, e05, e06, e07, e08];
    builds
        .into_iter()
        .enumerate()
        .map(|(i, build)| example("features", "plots", i + 1, build))
        .collect()
}

/// The page's `stocks`: AAPL's and GOOG's rows, each tagged with its
/// `Symbol`.
fn stocks() -> Dataset {
    let tag = |data: Dataset, symbol: &'static str| {
        data.into_iter()
            .map(move |row| row.with("Symbol", Value::text(symbol)))
    };
    Dataset::new(tag(data::aapl(), "AAPL").chain(tag(data::goog(), "GOOG")))
}

fn e01() -> Plot {
    Plot::new()
        .layer(Frame::new())
        .layer(Text::annotation("Hello, world!").frame_anchor(FrameAnchor::Middle))
}

fn e02() -> Plot {
    Plot::new().layer(Line::y_cols(data::aapl(), "Date", "Close"))
}

fn e03() -> Plot {
    Plot::new()
        .rule_y(0.)
        .layer(Line::y_cols(data::goog(), "Date", "Close").stroke(Color::red()))
        .layer(Line::y_cols(data::aapl(), "Date", "Close").stroke(Color::blue()))
}

fn e04() -> Plot {
    Plot::new()
        .color_scale(ColorScale::new().legend(true))
        .rule_y(0.)
        .layer(Line::y_cols(stocks(), "Date", "Close").stroke_col("Symbol"))
}

fn e05() -> Plot {
    Plot::new()
        .x_axis(Axis::new().padding(0.4))
        .layer(
            Bar::vertical_cols(data::alphabet(), "letter", "frequency")
                .dx(2.)
                .dy(2.),
        )
        .layer(
            Bar::vertical_cols(data::alphabet(), "letter", "frequency")
                .fill(Color::green())
                .dx(-2.)
                .dy(-2.),
        )
}

/// Each side of the outer frame extends to its corresponding margin.
fn e06() -> Plot {
    let (margin_top, margin_right, margin_bottom, margin_left) = (20., 20., 30., 40.);
    Plot::new()
        .margin_top(margin_top)
        .margin_right(margin_right)
        .margin_bottom(margin_bottom)
        .margin_left(margin_left)
        .grid(true)
        .layer(
            Frame::new()
                .stroke(Color::gray())
                .stroke_opacity(0.5)
                .insets([-margin_top, -margin_right, -margin_bottom, -margin_left]),
        )
        .layer(
            Bar::vertical_cols(data::alphabet(), "letter", "frequency").fill(Color::green()),
        )
        .layer(Frame::new())
}

/// The page's `fixed` toggle starts on: `aspectRatio: 1`.
fn e07() -> Plot {
    let fixed = true;
    let plot = Plot::new()
        .grid(true)
        .inset(10.)
        .color_scale(ColorScale::new().legend(true))
        .layer(Frame::new())
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .stroke_col("species"),
        );
    if fixed { plot.aspect_ratio(1.) } else { plot }
}

fn e08() -> Plot {
    Plot::new()
        .title("For charts, an informative title")
        .subtitle("Subtitle to follow with additional context")
        .caption("Figure 1. A chart with a title, subtitle, and caption.")
        .layer(Frame::new())
        .layer(
            Text::annotation("Titles, subtitles, captions, and annotations assist inter\u{ad}pretation by telling the reader what’s interesting. Don’t make the reader work to find what you already know.")
                .line_width(30.)
                .frame_anchor(FrameAnchor::Middle),
        )
}
