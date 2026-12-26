//! Hexgrid mark <VersionBadge version="0.5.0" />: `marks/hexgrid.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![example("marks", "hexgrid", 1, e01)]
}

fn e01() -> Plot {
    Plot::plot().mark(hexgrid()).mark(
        dot(data::penguins())
            .x("culmen_length_mm")
            .y("culmen_depth_mm")
            .fill("currentColor")
            .hexbin_output("r", GroupReducer::Count),
    )
}
