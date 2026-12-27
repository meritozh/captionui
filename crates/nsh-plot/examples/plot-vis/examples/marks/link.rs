//! Link mark: `marks/link.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "link", 1, e01),
        Example {
            height: 140.,
            ..example("marks", "link", 2, e02)
        },
        example("marks", "link", 3, e03),
        example("marks", "link", 4, e04),
    ]
}

fn e01() -> Plot {
    Plot::new()
        .grid(true)
        .inset(10.)
        .x_axis(Axis::log().label("Population"))
        .y_axis(Axis::new().label("Inequality").ticks(4))
        .color_scale(
            ColorScale::new()
                .scheme(Scheme::BuRd)
                .label("Change in inequality from 1980 to 2015")
                .legend(true)
                .tick_format("+f"),
        )
        .layer(
            Link::cols(
                data::metros(),
                "POP_1980",
                "R90_10_1980",
                "POP_2015",
                "R90_10_2015",
            )
            .stroke_by(|d| d.num("R90_10_2015") - d.num("R90_10_1980"))
            .marker_end(Marker::Arrow),
        )
        .layer(
            Text::cols(data::metros(), "POP_2015", "R90_10_2015", "nyt_display")
                .filter(|d| d.number("highlight").is_some_and(|h| h != 0.))
                .fill(Color::Current)
                .stroke(Color::Background)
                .dy(-8.),
        )
}

/// ```js
/// Plot.plot({axis: null, height: 120, inset: 20, insetRight: 120, marks: [
///   Plot.link(gods, Plot.treeLink({stroke: "node:internal"})),
///   Plot.dot(gods, Plot.treeNode({fill: "node:internal"})),
///   Plot.text(gods, Plot.treeNode({text: "node:name", stroke: "var(--vp-c-bg)", fill: "currentColor", dx: 6}))
/// ]})
/// ```
fn e02() -> Plot {
    let gods = || {
        Dataset::values_of(
            [
                "Chaos/Gaia/Mountains",
                "Chaos/Gaia/Pontus",
                "Chaos/Gaia/Uranus",
                "Chaos/Eros",
                "Chaos/Erebus",
                "Chaos/Tartarus",
            ]
            .map(Value::text),
        )
    };
    Plot::new()
        .no_axes()
        .height(120.)
        .inset(20.)
        .inset_right(120.)
        .layer(
            Link::from_data(gods())
                .transform(TreeLink::new(TreeSpec::default()))
                .stroke_col("node:internal"),
        )
        .layer(
            Scatter::from_data(gods())
                .transform(TreeNode::new(TreeSpec::default()))
                .fill_col("node:internal"),
        )
        .layer(
            Text::from_data(gods())
                .transform(TreeNode::new(TreeSpec::default()))
                .text_col("node:name")
                .halo(Color::Background, 3.0)
                .fill(Color::Current)
                .dx(6.),
        )
}

fn e03() -> Plot {
    let sf_to_paris = || {
        Link::new(
            [()],
            |_| -122.4194,
            |_| 37.7749,
            |_| 2.3522,
            |_| 48.8566,
        )
    };
    Plot::new()
        .projection("equal-earth")
        .layer(Geo::sphere())
        .layer(Geo::shape(data::land()).fill(Color::Current).fill_opacity(0.3))
        .layer(sf_to_paris().curve(Curve::Linear).stroke(Color::red()))
        .layer(
            sf_to_paris()
                .marker_start(Marker::Dot)
                .marker_end(Marker::Arrow)
                .stroke_width(1.5),
        )
}

fn e04() -> Plot {
    let ks = [0.6, 0.7, 0.8, 0.9, 1.];
    Plot::new()
        .aspect_ratio(1.)
        .margin_right(40.)
        .x_axis(
            Axis::new()
                .label("Median annual income (men, thousands)")
                .transform(|d| d / 1000.),
        )
        .y_axis(
            Axis::new()
                .label("Median annual income (women, thousands)")
                .transform(|d| d / 1000.),
        )
        .layer(
            Link::new(ks, |_| 0., |_| 0., |_| 102000., |&k| 102000. * k)
                .opacity_fn(|&k| if k == 1. { 1. } else { 0.2 }),
        )
        .layer(
            Text::new(
                ks,
                |_| 102000.,
                |&k| 102000. * k,
                |&k| {
                    if k == 1. {
                        "Equal".to_string()
                    } else {
                        format!("{:+.0}%", (k - 1.) * 100.)
                    }
                },
            )
            .anchor(TextAnchor::Start)
            .dx(6.),
        )
        .layer(Scatter::cols(data::income_gender(), "m", "f"))
}
