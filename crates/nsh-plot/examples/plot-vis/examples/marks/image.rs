//! Image mark <VersionBadge version="0.3.0" />: `marks/image.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "image", 1, e01),
        example("marks", "image", 2, e02),
        Example {
            height: 300.,
            ..example("marks", "image", 3, e03)
        },
        Example {
            height: 640.,
            ..example("marks", "image", 4, e04)
        },
        example("marks", "image", 5, e05),
    ]
}

/// Wikipedia portraits need network access. Bind a stable two-tone avatar to
/// each row instead so the native gallery and offline tests see the same PNGs.
/// The URI channel assumes square pixels in a square box, so apply the 3:4
/// portrait's top-aligned slice (or transparent meet gutters) before encoding.
fn portraits(slice: bool) -> Dataset {
    let rows = data::us_president_favorability();
    let avatars = rows.rows().iter().enumerate().map(|(i, row)| {
        let hue = |step: usize| (60 + (i * step) % 160) as u8;
        let background = [hue(73), hue(113), hue(37), 255];
        let side = if slice { 30 } else { 40 };
        let mut pixels = Vec::with_capacity(side * side * 4);
        for y in 0..side as i32 {
            for x in 0..side as i32 {
                let dx = x - side as i32 / 2;
                let pixel = if !(-15..15).contains(&dx) {
                    [0; 4]
                } else if dx * dx + (y - 12).pow(2) <= 49 || dx * dx + (y - 35).pow(2) <= 196 {
                    [255, 255, 255, 255]
                } else {
                    background
                };
                pixels.extend(pixel);
            }
        }
        let avatar = image_from_rgba(side as u32, side as u32, pixels);
        row.clone().with("avatar", Value::text(avatar.uri.clone()))
    });
    Dataset::new(avatars)
}

/// A column of the favorability table as a number.
fn pct(d: &Row, field: &str) -> f64 {
    d.number(field).unwrap_or(f64::NAN)
}

fn e01() -> Plot {
    Plot::new()
        .inset(20.)
        .x_axis(Axis::new().label("First inauguration date"))
        .y_axis(
            Axis::new()
                .grid(true)
                .label("Net favorability (%)")
                .tick_format("+f"),
        )
        .layer(Rule::y(0.))
        .layer(
            Image::new(
                portraits(false),
                |d| d.value("First Inauguration Date"),
                |d| {
                    pct(d, "Very Favorable %") + pct(d, "Somewhat Favorable %")
                        - pct(d, "Very Unfavorable %")
                        - pct(d, "Somewhat Unfavorable %")
                },
            )
            .src_col("avatar")
            .width(40.)
            .tip_title_col("Name"),
        )
}

fn e02() -> Plot {
    Plot::new()
        .inset_top(4.)
        .x_axis(Axis::new().inset(20.).label("First inauguration date"))
        .y_axis(
            Axis::new()
                .grid(true)
                .label("Any opinion (%)")
                .tick_format("+f"),
        )
        .layer(Rule::y(0.))
        .layer(
            Image::new(
                portraits(true),
                |d| d.value("First Inauguration Date"),
                |d| {
                    pct(d, "Very Favorable %")
                        + pct(d, "Somewhat Favorable %")
                        + pct(d, "Very Unfavorable %")
                        + pct(d, "Somewhat Unfavorable %")
                },
            )
            .src_col("avatar")
            .radius(20.)
            .preserve_aspect_ratio("xMidYMin slice")
            .tip_title_col("Name"),
        )
}

fn e03() -> Plot {
    Plot::new().inset(20.).height(280.).layer(
        Image::from_data(portraits(true))
            .x_col("First Inauguration Date")
            .src_col("avatar")
            .radius(20.)
            .preserve_aspect_ratio("xMidYMin slice")
            .transform(Dodge::y(DodgeAnchor::End).radius(20.).padding(1.))
            .tip_title_col("Name"),
    )
}

fn e04() -> Plot {
    Plot::new()
        .aspect_ratio(1.)
        .grid(true)
        .x_axis(Axis::new().label("Favorable opinion (%)"))
        .y_axis(Axis::new().label("Unfavorable opinion (%)"))
        .layer(Rule::y(0.))
        .layer(Rule::x(0.))
        .layer(
            Image::new(
                portraits(false),
                |d| pct(d, "Very Favorable %") + pct(d, "Somewhat Favorable %"),
                |d| pct(d, "Very Unfavorable %") + pct(d, "Somewhat Unfavorable %"),
            )
            .src_col("avatar")
            .tip_title_col("Name"),
        )
}

fn e05() -> Plot {
    // `style: {padding: "10px", color: "black", background:
    // "url(../sea-ice.jpg)", backgroundSize: "cover"}` has no port: the plot
    // has no background image.
    Plot::new()
        .margin(30.)
        .inset(10.)
        .grid(true)
        .layer(Frame::new())
        .layer(
            Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
                .fill(Color::WHITE)
                .stroke(Color::BLACK),
        )
}
