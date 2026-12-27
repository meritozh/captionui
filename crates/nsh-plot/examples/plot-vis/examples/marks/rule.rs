//! Rule mark: `marks/rule.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    (1..=8)
        .map(|i| {
            example(
                "marks",
                "rule",
                i,
                [e01, e02, e03, e04, e05, e06, e07, e08][i - 1],
            )
        })
        .collect()
}

fn e01() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true))
        .layer(Rule::y(0.).stroke(Color::red()))
        .layer(Line::cols(data::aapl(), "Date", "Close"))
}

fn e02() -> Plot {
    Plot::new()
        .y_axis(
            Axis::log()
                .grid(true)
                .label("Change in price (%)")
                .tick_format(|v: &Value| {
                    let d = v.as_number().unwrap_or(1.);
                    format!("{:+}", ((d - 1.) * 100.).round() as i64)
                }),
        )
        .layer(Rule::y(1.).stroke(Color::red()))
        .layer(
            Line::cols(data::aapl(), "Date", "Close")
                .transform(Normalize::y(NormalizeBasis::First)),
        )
}

fn e03() -> Plot {
    Plot::new().x_axis(Axis::new().domain(-4.0..=4.0)).layer(
        Rule::x_col(data::normal_samples(500, "x", 7), "x").stroke_opacity(0.2),
    )
}

fn e04() -> Plot {
    Plot::new()
        .y_axis(Axis::new().grid(true).label("Temperature (°C)"))
        .color_scale(ColorScale::new().scheme(Scheme::BuRd))
        .layer(Rule::y(0.))
        .layer(
            Rule::x_col(data::seattle(), "date")
                .y1_col("temp_min")
                .y2_col("temp_max")
                .stroke_col("temp_min"),
        )
}

fn e05() -> Plot {
    Plot::new()
        .inset(6.)
        .no_labels()
        .y_axis(Axis::new().grid(true).label("Stock price ($)"))
        .color_scale(ColorScale::typed(ScaleType::Threshold).colors([Color::red(), Color::green()]))
        .layer(
            Rule::x_col(data::aapl(), "Date")
                .y1_col("Low")
                .y2_col("High"),
        )
        .layer(
            Rule::x_col(data::aapl(), "Date")
                .y1_col("Open")
                .y2_col("Close")
                .stroke_by(|d| d.num("Close") - d.num("Open"))
                .stroke_width(4.),
        )
}

fn e06() -> Plot {
    Plot::new()
        .layer(
            Rule::x_col(data::simpsons(), "season")
                .y_set_col("imdb_rating")
                .transform(Group::x().y1_out(Reduce::Min).y2_out(Reduce::Max)),
        )
        .layer(
            Scatter::cols(data::simpsons(), "season", "imdb_rating")
                .fill(Color::Current)
                .stroke(Color::Background),
        )
        .layer(
            Line::y_cols(data::simpsons(), "season", "imdb_rating")
                .stroke(Color::red())
                .transform(Group::x().y_out(Reduce::Median)),
        )
}

fn e07() -> Plot {
    Plot::new()
        .x_axis(Axis::new().no_label())
        .y_axis(Axis::new().percent(true))
        .layer(
            Bar::vertical_cols(data::alphabet(), "letter", "frequency").fill(Color::blue()),
        )
        .layer(
            Rule::x_col(data::alphabet(), "letter")
                .y1(|d| d.num("frequency") * 0.9)
                .y2(|d| d.num("frequency") * 1.1)
                .marker(Marker::Tick),
        )
        .layer(Rule::y(0.))
}

fn e08() -> Plot {
    Plot::new()
        .x_axis(Axis::new().no_label().tick_padding(6.).tick_size(0.))
        .y_axis(Axis::new().percent(true))
        .layer(
            Rule::x_col(data::alphabet(), "letter")
                .y_set_col("frequency")
                .stroke_width(2.)
                .marker_end(Marker::Dot),
        )
}
