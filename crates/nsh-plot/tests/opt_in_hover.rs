//! The opt-in hover (`Plot::interaction`) on a grid of cells labelled by text
//! marks: the pointer and the keys land on the cells, never on their labels.

use nsh_plot::prelude::*;
use nsh_plot::theme::PlotTheme;
use nsh_plot::{Interaction, ScaleType};
use nsh_core::prelude::{Size, point, px};

const SIZE: (f32, f32) = (300., 200.);

/// Two columns by two rows of cells, each labelled by a text mark, hovered
/// by the opt-in layer.
fn grid() -> RetainedPlot {
    let rows: Vec<Table> = ["a", "b"]
        .iter()
        .flat_map(|column| {
            ["x", "y"].iter().map(move |row| {
                Table::empty()
                    .with("column", Value::text(*column))
                    .with("row", Value::text(*row))
                    .with("label", Value::text(format!("{column}{row}")))
            })
        })
        .collect();
    let plot = Plot::plot()
        .margin(0.)
        .no_axes()
        .x(|x| x.r#type(ScaleType::Band).domain(["a", "b"]))
        .y(|y| y.r#type(ScaleType::Band).domain(["x", "y"]))
        .mark(cell(rows.clone()).x("column").y("row"))
        .mark(text(rows).x("column").y("row").text("label"))
        .interaction(Interaction {
            enabled: true,
            crosshair: false,
            highlight: true,
        })
        .retained();
    let _ = plot.cached_drawing(Size::new(px(SIZE.0), px(SIZE.1)), &PlotTheme::default(), 2.);
    plot
}

#[test]
fn the_pointer_over_a_label_hovers_its_cell() {
    let plot = grid();
    // The middle of the first cell, where its label is drawn.
    let hit = plot
        .hit_test(point(px(SIZE.0 / 4.), px(SIZE.1 / 4.)))
        .expect("a cell is under the pointer");
    assert_eq!(hit.mark_index, 0, "the cell, not its label");
    assert!(hit.interval_box.is_some());
}

#[test]
fn the_keys_step_through_the_cells_only() {
    let plot = grid();
    let mut seen = Vec::new();
    let mut current = None;
    for _ in 0..8 {
        let hit = plot.step_hover(current, 1).expect("a datum to step to");
        assert_eq!(hit.mark_index, 0, "the keys never land on a label");
        seen.push(hit.row_index);
        current = Some(hit.flat_index);
    }
    // Four cells, then round again.
    assert_eq!(seen, [0, 1, 2, 3, 0, 1, 2, 3]);
}
