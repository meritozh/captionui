//! Filter transform: `transforms/filter.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![
        example("transforms", "filter", 1, e01),
        example("transforms", "filter", 2, e02),
        example("transforms", "filter", 3, e03),
        example("transforms", "filter", 4, e04),
    ]
}

/// The docs' `/[aeiouy]/i.test(d.letter)`.
fn is_vowel(d: &Row) -> bool {
    d.value("letter")
        .label()
        .chars()
        .any(|c| "aeiouy".contains(c.to_ascii_lowercase()))
}

/// `filter: "highlight"`: the field's truthiness.
fn highlight(d: &Row) -> bool {
    match d.value("highlight") {
        Value::Bool(b) => b,
        Value::Number(n) => n != 0.,
        Value::Text(t) => !t.is_empty(),
        _ => false,
    }
}

/// `Plot.text(metros, {filter: "highlight", x: "POP_2015", y: "R90_10_2015", text: "nyt_display", …})`
fn e01() -> Plot {
    Plot::new()
        .grid(true)
        .x_axis(Axis::log())
        .layer(Scatter::cols(data::metros(), "POP_2015", "R90_10_2015"))
        .layer(
            Text::cols(data::metros(), "POP_2015", "R90_10_2015", "nyt_display")
                .filter(highlight)
                .frame_anchor(FrameAnchor::Bottom)
                .dy(-6.),
        )
}

/// A bar chart with the vowels outlined, `filter: (d) => /[aeiouy]/i.test(d.letter)`.
fn e02() -> Plot {
    Plot::new()
        .layer(Bar::vertical_cols(data::alphabet(), "letter", "frequency"))
        .layer(
            Bar::vertical_cols(data::alphabet(), "letter", "frequency")
                .filter(is_vowel)
                .stroke(Color::red())
                .stroke_width(3.)
                .inset(-3.), // expand the bars
        )
}

/// `Plot.barY(alphabet, {filter: (d) => /[aeiouy]/i.test(d.letter), x: "letter", y: "frequency"})`
fn e03() -> Plot {
    Plot::new().layer(
        Bar::vertical_cols(data::alphabet(), "letter", "frequency").filter(is_vowel),
    )
}

/// `Plot.barY(alphabet.filter((d) => /[aeiouy]/i.test(d.letter)), {x: "letter", y: "frequency"})`:
/// filtering the data, not the mark, drops the consonants from the x domain.
fn e04() -> Plot {
    let vowels = Dataset::new(
        data::alphabet()
            .rows()
            .iter()
            .filter(|d| is_vowel(d))
            .cloned(),
    );
    Plot::new().layer(Bar::vertical_cols(vowels, "letter", "frequency"))
}
