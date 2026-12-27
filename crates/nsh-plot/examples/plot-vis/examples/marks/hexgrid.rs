//! Hexgrid mark <VersionBadge version="0.5.0" />: `marks/hexgrid.md`.

use crate::prelude::*;

pub fn examples() -> Vec<Example> {
    vec![example("marks", "hexgrid", 1, e01)]
}

fn e01() -> Plot {
    Plot::new().layer(Hexgrid::new()).layer(
        Scatter::cols(data::penguins(), "culmen_length_mm", "culmen_depth_mm")
            .fill(Color::Current)
            .transform(HexbinTransform::new(20.0).r(Reduce::Count)),
    )
}
