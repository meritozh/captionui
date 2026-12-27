//! The opt-in hover (`Plot::interaction`) on a grid of cells labelled by text
//! marks: the pointer and the keys land on the cells, never on their labels.

use nsh_core::prelude::{Size, point, px};
use nsh_plot::prelude::*;

const SIZE: (f32, f32) = (300., 200.);

struct GridCell {
    column: &'static str,
    row: &'static str,
    label: String,
}

/// Two columns by two rows of cells, each labelled by a text mark, hovered
/// by the opt-in layer.
fn grid() -> RetainedPlot {
    let rows: Vec<GridCell> = ["a", "b"]
        .iter()
        .flat_map(|&column| {
            ["x", "y"].iter().map(move |&row| GridCell {
                column,
                row,
                label: format!("{column}{row}"),
            })
        })
        .collect();
    let plot = Plot::new()
        .margin(0.)
        .no_axes()
        .x_axis(Axis::band().domain(["a", "b"]))
        .y_axis(Axis::band().domain(["x", "y"]))
        .layer(Cell::new(&rows, |d| d.column, |d| d.row))
        .layer(Text::new_str(&rows, |d| d.column, |d| d.row, |d| &d.label))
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
