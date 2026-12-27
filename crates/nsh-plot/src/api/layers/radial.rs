//! Radial and proportional marks: [`Pie`], [`Arc`], and [`Waffle`].

use crate::api::data::{Accessor, IntoDataRef, IntoValue, Row};
use crate::api::layers::{LayerCore, impl_data_layer};
use crate::mark::MarkKind;
use crate::table::IntoSharedString;

// ---------------------------------------------------------------------------
// Pie
// ---------------------------------------------------------------------------

/// Pie / donut chart mark (`Pie::new`).
pub struct Pie<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Pie);

impl<'a, T> Pie<'a, T> {
    pub fn new<V: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        value: impl Fn(&T) -> V + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Pie, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(value));
        Self { core }
    }

    /// Inner radius fraction (`0.0..0.99`) for donut charts.
    pub fn inner_radius(mut self, ratio: f32) -> Self {
        self.core.mark.style.inner_radius = ratio.clamp(0.0, 0.99);
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.core.mark.style.corner_radius = radius;
        self
    }
}

impl<'a> Pie<'a, Row> {
    pub fn col(data: impl IntoDataRef<'a, Item = Row>, value: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::Pie, data.into_data_ref());
        core.mat.y = Some(Accessor::column(value));
        Self { core }
    }
}

// ---------------------------------------------------------------------------
// Arc
// ---------------------------------------------------------------------------

/// Radial arc / ring mark (`Arc::new`, `Arc::from_data`).
pub struct Arc<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Arc);

impl<'a, T> Arc<'a, T> {
    pub fn new<V: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        value: impl Fn(&T) -> V + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Arc, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(value));
        Self { core }
    }

    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Arc, data.into_data_ref()),
        }
    }

    pub fn x1<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x1 = Some(Accessor::from_fn(f));
        self
    }

    pub fn x2<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x2 = Some(Accessor::from_fn(f));
        self
    }

    /// Inner radius fraction (`0.0..0.99`).
    pub fn inner_radius(mut self, ratio: f32) -> Self {
        self.core.mark.style.inner_radius = ratio.clamp(0.0, 0.99);
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.core.mark.style.corner_radius = radius;
        self
    }
}

impl<'a> Arc<'a, Row> {
    pub fn col(data: impl IntoDataRef<'a, Item = Row>, value: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::Arc, data.into_data_ref());
        core.mat.y = Some(Accessor::column(value));
        Self { core }
    }

    pub fn x1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x1 = Some(Accessor::column(col));
        self
    }

    pub fn x2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x2 = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Waffle
// ---------------------------------------------------------------------------

/// Unit-square waffle chart (`Waffle::vertical`, `Waffle::horizontal`, `Waffle::grid`).
pub struct Waffle<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Waffle);

impl<'a, T> Waffle<'a, T> {
    /// Vertical waffle bars along `y` over categories `x`.
    pub fn vertical<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::WaffleY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Vertical waffle bars where `y` comes from a transform (e.g. `Group::x()`).
    pub fn vertical_from<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::WaffleY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// Vertical waffle bars over raw data (e.g. stacked single column).
    pub fn vertical_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::WaffleY, data.into_data_ref()),
        }
    }

    /// Horizontal waffle bars along `x` over categories `y`.
    pub fn horizontal<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::WaffleX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal waffle bars where `x` comes from a transform.
    pub fn horizontal_from<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::WaffleX, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal waffle bars over raw data.
    pub fn horizontal_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::WaffleX, data.into_data_ref()),
        }
    }

    /// Proportional grid waffle mark (`MarkKind::Waffle`).
    pub fn grid<V: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        value: impl Fn(&T) -> V + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Waffle, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(value));
        Self { core }
    }

    pub fn x_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x = Some(Accessor::from_fn(f));
        self
    }

    pub fn y_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y = Some(Accessor::from_fn(f));
        self
    }

    pub fn x1<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x1 = Some(Accessor::from_fn(f));
        self
    }

    pub fn x2<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x2 = Some(Accessor::from_fn(f));
        self
    }

    pub fn y1<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y1 = Some(Accessor::from_fn(f));
        self
    }

    pub fn y2<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y2 = Some(Accessor::from_fn(f));
        self
    }

    /// Data value represented by a single waffle cell (default: `1.0`).
    pub fn unit(mut self, unit: f32) -> Self {
        self.core.mark.style.unit = unit;
        self
    }

    /// Gap between waffle cells in pixels.
    pub fn gap(mut self, pixels: f32) -> Self {
        self.core.mark.style.gap = pixels;
        self
    }

    /// Number of cells per row (vertical) or column (horizontal).
    pub fn multiple(mut self, cells: usize) -> Self {
        self.core.mark.style.multiple = Some(cells.max(1));
        self
    }

    /// Round waffle cell corners in pixels.
    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.core.mark.style.corner_radius = radius;
        self
    }
}

impl<'a> Waffle<'a, Row> {
    pub fn vertical_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::WaffleY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn horizontal_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::WaffleX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn x_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x = Some(Accessor::column(col));
        self
    }

    pub fn y_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y = Some(Accessor::column(col));
        self
    }
}
