//! Directional & connector marks: [`Link`], [`Arrow`], [`Vector`], and [`Spike`].

use crate::api::data::{Accessor, IntoDataRef, IntoValue, NumberBinding, Row};
use crate::api::layers::{LayerCore, impl_data_layer};
use crate::mark::{Curve, MarkKind, Marker, Sweep, VectorAnchor};
use crate::table::IntoSharedString;

// ---------------------------------------------------------------------------
// Link
// ---------------------------------------------------------------------------

/// Straight or curved segment connecting `(x1, y1)` to `(x2, y2)`.
pub struct Link<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Link);

impl<'a, T> Link<'a, T> {
    pub fn new<X1: IntoValue, Y1: IntoValue, X2: IntoValue, Y2: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x1: impl Fn(&T) -> X1 + 'a,
        y1: impl Fn(&T) -> Y1 + 'a,
        x2: impl Fn(&T) -> X2 + 'a,
        y2: impl Fn(&T) -> Y2 + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Link, data.into_data_ref());
        core.mat.x1 = Some(Accessor::from_fn(x1));
        core.mat.y1 = Some(Accessor::from_fn(y1));
        core.mat.x2 = Some(Accessor::from_fn(x2));
        core.mat.y2 = Some(Accessor::from_fn(y2));
        Self { core }
    }

    /// Link layer whose endpoints are supplied by a transform (such as [`TreeLink`](crate::api::TreeLink)).
    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Link, data.into_data_ref()),
        }
    }

    pub fn x_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x = Some(Accessor::from_fn(f));
        self
    }

    pub fn y_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y = Some(Accessor::from_fn(f));
        self
    }

    pub fn curve(mut self, curve: Curve) -> Self {
        self.core.mark.style.curve = curve;
        self
    }

    pub fn dash(mut self, dash: impl IntoIterator<Item = f32>) -> Self {
        self.core.mark.style.dash = dash.into_iter().collect();
        self
    }

    pub fn marker(mut self, marker: Marker) -> Self {
        self.core.mark.style.markers = [Some(marker); 3];
        self
    }

    pub fn marker_start(mut self, marker: Marker) -> Self {
        self.core.mark.style.markers[0] = Some(marker);
        self
    }

    pub fn marker_end(mut self, marker: Marker) -> Self {
        self.core.mark.style.markers[2] = Some(marker);
        self
    }
}

impl<'a> Link<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x1: impl IntoSharedString,
        y1: impl IntoSharedString,
        x2: impl IntoSharedString,
        y2: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Link, data.into_data_ref());
        core.mat.x1 = Some(Accessor::column(x1));
        core.mat.y1 = Some(Accessor::column(y1));
        core.mat.x2 = Some(Accessor::column(x2));
        core.mat.y2 = Some(Accessor::column(y2));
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

    pub fn x1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x1 = Some(Accessor::column(col));
        self
    }

    pub fn y1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y1 = Some(Accessor::column(col));
        self
    }

    pub fn x2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x2 = Some(Accessor::column(col));
        self
    }

    pub fn y2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y2 = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Arrow
// ---------------------------------------------------------------------------

/// Curved arrow connecting `(x1, y1)` to `(x2, y2)`.
pub struct Arrow<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Arrow);

impl<'a, T> Arrow<'a, T> {
    pub fn new<X1: IntoValue, Y1: IntoValue, X2: IntoValue, Y2: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x1: impl Fn(&T) -> X1 + 'a,
        y1: impl Fn(&T) -> Y1 + 'a,
        x2: impl Fn(&T) -> X2 + 'a,
        y2: impl Fn(&T) -> Y2 + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Arrow, data.into_data_ref());
        core.mat.x1 = Some(Accessor::from_fn(x1));
        core.mat.y1 = Some(Accessor::from_fn(y1));
        core.mat.x2 = Some(Accessor::from_fn(x2));
        core.mat.y2 = Some(Accessor::from_fn(y2));
        Self { core }
    }

    /// Arrow layer whose endpoints are produced by a transform (e.g. `Group::y().x1_out(...).x2_out(...)`).
    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Arrow, data.into_data_ref()),
        }
    }

    pub fn x_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x = Some(Accessor::from_fn(f));
        self
    }

    pub fn y_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y = Some(Accessor::from_fn(f));
        self
    }

    pub fn x_const(mut self, value: impl IntoValue) -> Self {
        self.core.mat.x = Some(Accessor::Constant(value.into_value()));
        self
    }

    pub fn y_const(mut self, value: impl IntoValue) -> Self {
        self.core.mat.y = Some(Accessor::Constant(value.into_value()));
        self
    }

    /// Curve bend angle in degrees.
    pub fn bend(mut self, degrees: f32) -> Self {
        self.core.mark.style.bend = degrees;
        self
    }

    /// Bend direction relative to endpoint ordering.
    pub fn sweep(mut self, sweep: Sweep) -> Self {
        self.core.mark.style.sweep = sweep;
        self
    }

    /// Angle between the arrowhead wings in degrees.
    pub fn head_angle(mut self, degrees: f32) -> Self {
        self.core.mark.style.head_angle = degrees;
        self
    }

    /// Length of the arrowhead wings in pixels.
    pub fn head_length(mut self, pixels: f32) -> Self {
        self.core.mark.style.head_length = pixels;
        self
    }

    pub fn inset(mut self, pixels: f32) -> Self {
        self.core.mark.style.inset = Some(pixels);
        self
    }
}

impl<'a> Arrow<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x1: impl IntoSharedString,
        y1: impl IntoSharedString,
        x2: impl IntoSharedString,
        y2: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Arrow, data.into_data_ref());
        core.mat.x1 = Some(Accessor::column(x1));
        core.mat.y1 = Some(Accessor::column(y1));
        core.mat.x2 = Some(Accessor::column(x2));
        core.mat.y2 = Some(Accessor::column(y2));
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

    pub fn x1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x1 = Some(Accessor::column(col));
        self
    }

    pub fn y1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y1 = Some(Accessor::column(col));
        self
    }

    pub fn x2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x2 = Some(Accessor::column(col));
        self
    }

    pub fn y2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y2 = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Vector
// ---------------------------------------------------------------------------

/// Oriented vector arrow at `(x, y)` with length and rotation channels.
pub struct Vector<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Vector);

impl Vector<'static, Row> {
    /// 1D horizontal vectors over plain `x` values.
    pub fn x_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::VectorX,
                crate::api::data::DataRef::Dataset(
                    crate::table::Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    crate::table::Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> Vector<'a, T> {
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Vector, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn x<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::VectorX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    pub fn y<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::VectorY, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Vector, data.into_data_ref()),
        }
    }

    /// Constant vector length in pixels.
    pub fn length(mut self, pixels: f32) -> Self {
        self.core.mat.length = Some(NumberBinding::Constant(pixels));
        self
    }

    /// Scale vector length from data through the plot's length scale.
    pub fn length_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.length = Some(NumberBinding::Scaled(Accessor::from_fn(f)));
        self
    }

    /// Constant clockwise rotation in degrees.
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.core.mat.rotate = Some(NumberBinding::Constant(degrees));
        self
    }

    /// Per-datum clockwise rotation in degrees.
    pub fn rotate_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.rotate = Some(NumberBinding::Scaled(Accessor::from_fn(f)));
        self
    }

    pub fn anchor(mut self, anchor: VectorAnchor) -> Self {
        self.core.mark.style.anchor = anchor;
        self
    }
}

impl<'a> Vector<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Vector, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn length_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.length = Some(NumberBinding::Scaled(Accessor::column(col)));
        self
    }

    pub fn rotate_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.rotate = Some(NumberBinding::Scaled(Accessor::column(col)));
        self
    }
}

// ---------------------------------------------------------------------------
// Spike
// ---------------------------------------------------------------------------

/// Triangular spike marker rising from `(x, y)` (commonly used on maps).
pub struct Spike<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Spike);

impl<'a, T> Spike<'a, T> {
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Spike, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Spike positioned by a transform (such as [`GeoCentroid`](crate::api::GeoCentroid)).
    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Spike, data.into_data_ref()),
        }
    }

    pub fn length(mut self, pixels: f32) -> Self {
        self.core.mat.length = Some(NumberBinding::Constant(pixels));
        self
    }

    pub fn length_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.length = Some(NumberBinding::Scaled(Accessor::from_fn(f)));
        self
    }

    pub fn rotate(mut self, degrees: f32) -> Self {
        self.core.mat.rotate = Some(NumberBinding::Constant(degrees));
        self
    }

    pub fn anchor(mut self, anchor: VectorAnchor) -> Self {
        self.core.mark.style.anchor = anchor;
        self
    }
}

impl<'a> Spike<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Spike, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn length_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.length = Some(NumberBinding::Scaled(Accessor::column(col)));
        self
    }
}
