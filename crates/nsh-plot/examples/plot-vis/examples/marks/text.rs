//! Text mark: `marks/text.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("marks", "text", 1, e01),
        example("marks", "text", 2, e02),
        example("marks", "text", 3, e03),
        example("marks", "text", 4, e04),
        Example {
            height: 620.,
            ..example("marks", "text", 5, e05)
        },
        Example {
            height: 200.,
            ..example("marks", "text", 6, e06)
        },
        Example {
            height: 320.,
            ..example("marks", "text", 7, e07)
        },
    ]
}

fn e01() -> Plot {
    Plot::new()
        .no_labels()
        .y_axis(Axis::new().grid(true).label("Frequency (%)").percent(true))
        .layer(Bar::vertical_cols(data::alphabet(), "letter", "frequency"))
        .layer(
            Text::from_data(data::alphabet())
                .x_col("letter")
                .y_col("frequency")
                .text_by(|d| format!("{:.1}", d.num("frequency") * 100.))
                .dy(-6.)
                .line_anchor(LineAnchor::Bottom),
        )
        .layer(Rule::y(0.))
}

fn e02() -> Plot {
    let every_five: Dataset = data::driving()
        .rows()
        .iter()
        .filter(|d| d.num("year") as i64 % 5 == 0)
        .cloned()
        .collect();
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
            Text::from_data(every_five)
                .x_col("miles")
                .y_col("gas")
                .text_by(|d| format!("{}", d.num("year")))
                .dy(-6.)
                .line_anchor(LineAnchor::Bottom),
        )
}

fn e03() -> Plot {
    Plot::new()
        .y_axis(
            Axis::new()
                .grid(true)
                .label("Travelers per day (millions)")
                .transform(|d| d / 1e6),
        )
        .layer(Rule::y(0.))
        .layer(Line::cols(data::travelers(), "date", "previous").stroke_opacity(0.5))
        .layer(Line::cols(data::travelers(), "date", "current"))
        .layer(
            Text::from_data(data::travelers())
                .x_col("date")
                .y_col("previous")
                .text_const("2019")
                .fill_opacity(0.5)
                .line_anchor(LineAnchor::Bottom)
                .dy(-6.)
                .transform(Select::first()),
        )
        .layer(
            Text::from_data(data::travelers())
                .x_col("date")
                .y_col("current")
                .text_const("2020")
                .line_anchor(LineAnchor::Top)
                .dy(6.)
                .transform(Select::first()),
        )
}

/// `width: 240` has no counterpart: the timetable spans the full width.
fn e04() -> Plot {
    Plot::new()
        .width(240.)
        .no_axes()
        .x_axis(Axis::point())
        .y_axis(Axis::point().domain_iter((4..25).map(|h| h as f64)))
        .color_scale(
            ColorScale::new()
                .domain(["N", "L", "B"])
                .colors([Color::Current, Color::hex(0xcd853f), Color::brown()])
                .legend(true),
        )
        .layer(
            Text::from_data(Dataset::tuples([[0.5, 4.]]))
                .text_const("Northbound")
                .anchor(TextAnchor::Start)
                .dx(16.),
        )
        .layer(
            Text::from_data(Dataset::tuples([[-0.5, 4.]]))
                .text_const("Southbound")
                .anchor(TextAnchor::End)
                .dx(-16.),
        )
        .layer(Text::new(
            (5..25).collect::<Vec<i64>>(),
            |_| 0.,
            |&y| y as f64,
            |&y| {
                let hour = if y % 12 == 0 { 12 } else { y % 12 };
                format!("{hour}{}", if y % 24 >= 12 { "p" } else { "a" })
            },
        ))
        .layer(
            Text::from_data(data::caltrain())
                .x_by(|d| {
                    if d.text("orientation").is_some_and(|o| o.as_ref() == "N") {
                        1.
                    } else {
                        -1.
                    }
                })
                .y_col("hours")
                .fill_col("type")
                .text_col("minutes")
                .transform(Stack::x().anchor(StackAnchor::End)),
        )
        .layer(Rule::x_values([-0.5, 0.5]))
}

fn e05() -> Plot {
    Plot::new()
        .aspect_ratio(1.)
        .inset(10.)
        .grid(true)
        .layer(Text::from_data(Dataset::tuples((0..151).map(|i| {
            let i = i as f64;
            [i.sqrt() * (i / 10.).sin(), i.sqrt() * (i / 10.).cos()]
        }))))
}

fn e06() -> Plot {
    Plot::new().height(200.).layer(Frame::new()).layer(
        Text::annotation(
            r#"This Is Just To Say
William Carlos Williams, 1934

I have eaten
the plums
that were in
the icebox

and which
you were probably
saving
for breakfast

Forgive me
they were delicious
so sweet
and so cold"#,
        )
        .frame_anchor(FrameAnchor::Middle),
    )
}

const MOBY_DICK: [&str; 3] = [
    "Call me Ishmael. Some years ago — never mind how long precisely — having little or no money in my purse, and nothing particular to interest me on shore, I thought I would sail about a little and see the watery part of the world. It is a way I have of driving off the spleen and regulating the circulation. Whenever I find myself growing grim about the mouth; whenever it is a damp, drizzly November in my soul; whenever I find myself involuntarily pausing before cof\u{ad}fin warehouses, and bringing up the rear of every funeral I meet; and especially whenever my hypos get such an upper hand of me, that it requires a strong moral principle to prevent me from deliberately stepping into the street, and methodically knocking people’s hats off — then, I account it high time to get to sea as soon as I can. This is my substitute for pistol and ball. With a philosophical flourish Cato throws himself upon his sword; I quietly take to the ship. There is nothing surprising in this. If they but knew it, almost all men in their degree, some time or other, cherish very nearly the same feelings towards the ocean with me.",
    "There now is your insular city of the Manhattoes, belted round by wharves as Indian isles by coral reefs — commerce surrounds it with her surf. Right and left, the streets take you waterward. Its extreme downtown is the battery, where that noble mole is washed by waves, and cooled by breezes, which a few hours previous were out of sight of land. Look at the crowds of water-gazers there.",
    "Circumambulate the city of a dreamy Sabbath afternoon. Go from Corlears Hook to Coenties Slip, and from thence, by Whitehall, northward. What do you see? — Posted like silent sentinels all around the town, stand thousands upon thousands of mortal men fixed in ocean reveries. Some leaning against the spiles; some seated upon the pier-heads; some looking over the bulwarks of ships from China; some high aloft in the rigging, as if striving to get a still better seaward peep. But these are all landsmen; of week days pent up in lath and plaster — tied to counters, nailed to benches, clinched to desks. How then is this? Are the green fields gone? What do they here?",
];

fn e07() -> Plot {
    Plot::new()
        .height(320.)
        .x_axis(
            Axis::point()
                .align(0.)
                .anchor(AxisAnchor::Top)
                .tick_size(0.),
        )
        .layer(
            Text::from_data(MOBY_DICK.iter().enumerate().collect::<Vec<_>>())
                .x_by(|&(i, _)| (1 + i) as f64) // paragraph number
                .text_by(|&(_, p)| *p)
                .line_width(20.)
                .frame_anchor(FrameAnchor::Top)
                .anchor(TextAnchor::Start),
        )
}
