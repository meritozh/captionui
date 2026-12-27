//! Core 2D marks: [`Scatter`], [`Line`], [`Area`], [`Bar`], [`Rect`], [`Cell`],
//! [`Rule`], [`Tick`], and [`Text`].

use crate::api::color::{Color, FontVariant};
use crate::api::data::{Accessor, DataRef, IntoDataRef, IntoValue, NumberBinding, Row};
use crate::api::layers::{LayerCore, impl_data_layer};
use crate::mark::{Curve, FrameAnchor, Interval, LineAnchor, MarkKind, Marker, TextAnchor};
use crate::options::TickFormat;
use crate::style::Symbol;
use crate::table::{Dataset, IntoSharedString};
use crate::value::Value;

// ---------------------------------------------------------------------------
// Scatter (Dot)
// ---------------------------------------------------------------------------

/// Point / scatter mark (`Scatter::new`, `Scatter::x`, `Scatter::y`).
pub struct Scatter<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Scatter);

impl Scatter<'static, Row> {
    /// 1D horizontal dot strip over plain values (e.g. `[1.0, 2.5, 4.0]`).
    pub fn x_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::DotX,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }

    /// 1D vertical dot strip over plain values.
    pub fn y_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::DotY,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> Scatter<'a, T> {
    /// 2D scatter plot over `data` positioned by `x` and `y` closures.
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Dot, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// 1D dot strip laid along `x`.
    pub fn x<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DotX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// 1D dot strip laid along `y`.
    pub fn y<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::DotY, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Scatter over `data` whose `x`/`y` are inferred from tuples or set by a transform
    /// (such as [`GeoCentroid`](crate::api::GeoCentroid) or [`TreeNode`](crate::api::TreeNode)).
    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Dot, data.into_data_ref()),
        }
    }

    pub fn x_by<V: IntoValue>(mut self, x: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x = Some(Accessor::from_fn(x));
        self
    }

    pub fn y_by<V: IntoValue>(mut self, y: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y = Some(Accessor::from_fn(y));
        self
    }

    /// Constant dot radius in pixels (default: `3.0`).
    pub fn radius(mut self, px: f32) -> Self {
        self.core.mat.r = Some(NumberBinding::Constant(px));
        self
    }

    /// Scale dot radius from data through the plot's radius scale.
    pub fn radius_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.r = Some(NumberBinding::Scaled(Accessor::from_fn(f)));
        self
    }

    /// Compute dot radius directly in pixels per datum (unscaled).
    pub fn radius_fn(mut self, f: impl Fn(&T) -> f32 + 'a) -> Self {
        self.core.mat.r = Some(NumberBinding::Direct(Box::new(f)));
        self
    }

    /// Constant marker symbol shape ([`Symbol`]).
    pub fn symbol(mut self, symbol: Symbol) -> Self {
        self.core.mark.style.symbol = symbol;
        self.core.mat.symbol = Some(Accessor::Constant(Value::Text(
            nsh_core::prelude::SharedString::new_static(symbol.name()),
        )));
        self
    }

    /// Encode dot symbol from data through the plot's symbol scale.
    pub fn symbol_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.symbol = Some(Accessor::from_fn(f));
        self
    }

    pub fn frame_anchor(mut self, anchor: FrameAnchor) -> Self {
        self.core.mark.style.frame_anchor = Some(anchor);
        self
    }

    pub fn interval(mut self, interval: Interval) -> Self {
        self.core.mark.interval = Some(interval);
        self
    }
}

impl<'a> Scatter<'a, Row> {
    /// Zero-copy 2D scatter reading named columns from a dynamic [`Dataset`].
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Dot, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    /// Zero-copy 1D horizontal dot strip reading a named column.
    pub fn x_col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::DotX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }

    /// 1D horizontal dot strip over raw data.
    pub fn x_data(data: impl IntoDataRef<'a, Item = Row>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::DotX, data.into_data_ref()),
        }
    }

    /// Zero-copy 1D vertical dot strip reading a named column.
    pub fn y_col(data: impl IntoDataRef<'a, Item = Row>, y: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::DotY, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    /// 1D vertical dot strip over raw data.
    pub fn y_data(data: impl IntoDataRef<'a, Item = Row>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::DotY, data.into_data_ref()),
        }
    }

    pub fn x_set_col(mut self, x: impl IntoSharedString) -> Self {
        self.core.mat.x = Some(Accessor::column(x));
        self
    }

    pub fn y_set_col(mut self, y: impl IntoSharedString) -> Self {
        self.core.mat.y = Some(Accessor::column(y));
        self
    }

    pub fn x_identity(mut self) -> Self {
        self.core.mat.x = Some(Accessor::ValueIdentity);
        self
    }

    pub fn y_identity(mut self) -> Self {
        self.core.mat.y = Some(Accessor::ValueIdentity);
        self
    }

    pub fn radius_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.r = Some(NumberBinding::Scaled(Accessor::column(col)));
        self
    }

    pub fn radius_identity(mut self) -> Self {
        self.core.mat.r = Some(NumberBinding::Scaled(Accessor::ValueIdentity));
        self
    }

    pub fn symbol_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.symbol = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Line
// ---------------------------------------------------------------------------

/// Connected line mark (`Line::new`, `Line::y`, `Line::x`, `Line::from_values`).
pub struct Line<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Line);

impl Line<'static, Row> {
    /// Line from a plain sequence of `y` values indexed along `x` (`0, 1, 2, …`).
    pub fn from_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::LineY,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }

    /// Line from `x` values indexed along `y`.
    pub fn from_x_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::LineX,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> Line<'a, T> {
    /// 2D line connecting points `(x, y)` in data order.
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Line, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Line with `y` as dependent variable (`LineY`).
    pub fn y<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LineY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Line with `x` as dependent variable (`LineX`).
    pub fn x<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LineX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Line over `data` using default tuple or transform channels.
    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Line, data.into_data_ref()),
        }
    }

    /// `LineY` over `data` where `y` is supplied by a transform (e.g. `Bin` / `Group`).
    pub fn y_from<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LineY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// `LineX` over `data` where `x` is supplied by a transform.
    pub fn x_from<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LineX, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn x_by<V: IntoValue>(mut self, x: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.x = Some(Accessor::from_fn(x));
        self
    }

    pub fn y_by<V: IntoValue>(mut self, y: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.y = Some(Accessor::from_fn(y));
        self
    }

    /// Curve interpolation between vertices ([`Curve`]).
    pub fn curve(mut self, curve: Curve) -> Self {
        self.core.mark.style.curve = curve;
        self
    }

    /// Curve tension (`cardinal`, `catmull-rom` alpha, `bundle` beta).
    pub fn tension(mut self, tension: f32) -> Self {
        self.core.mark.style.tension = Some(tension);
        self
    }

    /// Stroke dash pattern in pixels (e.g. `[4.0, 4.0]`).
    pub fn dash(mut self, dash: impl IntoIterator<Item = f32>) -> Self {
        self.core.mark.style.dash = dash.into_iter().collect();
        self
    }

    /// Draw the same [`Marker`] at start, middle, and end vertices.
    pub fn marker(mut self, marker: Marker) -> Self {
        self.core.mark.style.markers = [Some(marker); 3];
        self
    }

    /// Draw a [`Marker`] at the first vertex.
    pub fn marker_start(mut self, marker: Marker) -> Self {
        self.core.mark.style.markers[0] = Some(marker);
        self
    }

    /// Draw a [`Marker`] at interior vertices.
    pub fn marker_mid(mut self, marker: Marker) -> Self {
        self.core.mark.style.markers[1] = Some(marker);
        self
    }

    /// Draw a [`Marker`] at the last vertex.
    pub fn marker_end(mut self, marker: Marker) -> Self {
        self.core.mark.style.markers[2] = Some(marker);
        self
    }

    pub fn interval(mut self, interval: Interval) -> Self {
        self.core.mark.interval = Some(interval);
        self
    }
}

impl<'a> Line<'a, Row> {
    /// Zero-copy 2D line reading named columns from a dynamic [`Dataset`].
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Line, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    /// Zero-copy `LineY` reading named columns from a dynamic [`Dataset`].
    pub fn y_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LineY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    /// Zero-copy `LineX` reading named columns from a dynamic [`Dataset`].
    pub fn x_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::LineX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    /// `LineY` reading `x` from a column (`y` supplied by a transform such as `Bin` or `Group`).
    pub fn y_x_col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::LineY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }

    /// `LineX` reading `y` from a column (`x` supplied by a transform).
    pub fn x_y_col(data: impl IntoDataRef<'a, Item = Row>, y: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::LineX, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    /// `LineY` from a [`Dataset`] of plain values (or where `y` comes from a transform).
    pub fn y_data(data: impl IntoDataRef<'a, Item = Row>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::LineY, data.into_data_ref()),
        }
    }

    /// `LineX` from a [`Dataset`] of plain values (or where `x` comes from a transform).
    pub fn x_data(data: impl IntoDataRef<'a, Item = Row>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::LineX, data.into_data_ref()),
        }
    }

    pub fn x_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x = Some(Accessor::column(col));
        self
    }

    pub fn y_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y = Some(Accessor::column(col));
        self
    }

    pub fn x_identity(mut self) -> Self {
        self.core.mat.x = Some(Accessor::ValueIdentity);
        self
    }

    pub fn y_identity(mut self) -> Self {
        self.core.mat.y = Some(Accessor::ValueIdentity);
        self
    }
}

// ---------------------------------------------------------------------------
// Area
// ---------------------------------------------------------------------------

/// Filled area mark (`Area::vertical`, `Area::horizontal`, `Area::vertical_band`, `Area::horizontal_band`).
pub struct Area<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Area);

impl Area<'static, Row> {
    /// Vertical area over plain `y` values indexed by position.
    pub fn vertical_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::AreaY,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }

    /// Horizontal area over plain `x` values indexed by position.
    pub fn horizontal_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::AreaX,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> Area<'a, T> {
    /// Vertical area between baseline `0` and `(x, y)` (stacked automatically when series are present).
    pub fn vertical<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Vertical ribbon / confidence band between `y1` and `y2` along `x`.
    pub fn vertical_band<X: IntoValue, Y1: IntoValue, Y2: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y1: impl Fn(&T) -> Y1 + 'a,
        y2: impl Fn(&T) -> Y2 + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y1 = Some(Accessor::from_fn(y1));
        core.mat.y2 = Some(Accessor::from_fn(y2));
        Self { core }
    }

    /// Vertical area whose `y` is computed by a transform (`Bin`, `Group`).
    pub fn vertical_from<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// Horizontal area between baseline `0` and `(x, y)`.
    pub fn horizontal<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal ribbon between `x1` and `x2` along `y`.
    pub fn horizontal_band<X1: IntoValue, X2: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x1: impl Fn(&T) -> X1 + 'a,
        x2: impl Fn(&T) -> X2 + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaX, data.into_data_ref());
        core.mat.x1 = Some(Accessor::from_fn(x1));
        core.mat.x2 = Some(Accessor::from_fn(x2));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal area whose `x` is computed by a transform.
    pub fn horizontal_from<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaX, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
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

    pub fn curve(mut self, curve: Curve) -> Self {
        self.core.mark.style.curve = curve;
        self
    }

    pub fn tension(mut self, tension: f32) -> Self {
        self.core.mark.style.tension = Some(tension);
        self
    }

    /// Also stroke the area's upper edge (fading fill opacity to `0.3` if unset).
    pub fn top_line(mut self, show: bool) -> Self {
        self.core.mark.style.area_line = show;
        if show && self.core.mark.style.fill_opacity == 1.0 {
            self.core.mark.style.fill_opacity = 0.3;
        }
        self
    }

    pub fn interval(mut self, interval: Interval) -> Self {
        self.core.mark.interval = Some(interval);
        self
    }
}

impl<'a> Area<'a, Row> {
    pub fn vertical_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn vertical_band_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y1: impl IntoSharedString,
        y2: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y1 = Some(Accessor::column(y1));
        core.mat.y2 = Some(Accessor::column(y2));
        Self { core }
    }

    pub fn horizontal_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn vertical_x_col(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }

    pub fn horizontal_y_col(
        data: impl IntoDataRef<'a, Item = Row>,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaX, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn horizontal_band_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x1: impl IntoSharedString,
        x2: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::AreaX, data.into_data_ref());
        core.mat.x1 = Some(Accessor::column(x1));
        core.mat.x2 = Some(Accessor::column(x2));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn vertical_data(data: impl IntoDataRef<'a, Item = Row>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::AreaY, data.into_data_ref()),
        }
    }

    pub fn horizontal_data(data: impl IntoDataRef<'a, Item = Row>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::AreaX, data.into_data_ref()),
        }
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

    pub fn x2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x2 = Some(Accessor::column(col));
        self
    }

    pub fn y1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y1 = Some(Accessor::column(col));
        self
    }

    pub fn y2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y2 = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Bar
// ---------------------------------------------------------------------------

/// Categorical bar mark (`Bar::vertical`, `Bar::horizontal`).
pub struct Bar<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Bar);

impl Bar<'static, Row> {
    /// Vertical bars over plain `y` values indexed along `x`.
    pub fn vertical_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::BarY,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }

    /// Horizontal bars over plain `x` values indexed along `y`.
    pub fn horizontal_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::BarX,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> Bar<'a, T> {
    /// Vertical bars: discrete `x` bands with height `y`.
    pub fn vertical<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BarY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Vertical bars where `y` is computed by a transform (e.g. `Group::x()` count) or `y1`/`y2`.
    pub fn vertical_from<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BarY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// Vertical bars over `data` with channels supplied by transforms or explicit `.y1`/`.y2`.
    pub fn vertical_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::BarY, data.into_data_ref()),
        }
    }

    /// Horizontal bars: discrete `y` bands with length `x`.
    pub fn horizontal<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BarX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal bars where `x` is computed by a transform (e.g. `Group::y()` count) or `x1`/`x2`.
    pub fn horizontal_from<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BarX, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal bars over `data` with channels supplied by transforms or explicit `.x1`/`.x2`.
    pub fn horizontal_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::BarX, data.into_data_ref()),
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

    /// Round bar corners by `radius` pixels.
    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.core.mark.style.corner_radius = radius;
        self
    }

    /// Shrink bars inward by `px` on every side.
    pub fn inset(mut self, px: f32) -> Self {
        self.core.mark.style.inset = Some(px);
        self
    }

    /// Fill each bar with a vertical linear gradient from top (`0.0`) to bottom (`1.0`).
    pub fn vertical_gradient(
        mut self,
        stops: impl IntoIterator<Item = (f32, Color)>,
    ) -> Self {
        let stops: std::rc::Rc<[(f32, nsh_core::prelude::Hsla)]> = stops
            .into_iter()
            .filter_map(|(pos, c)| c.to_hsla().map(|h| (pos, h)))
            .collect::<Vec<_>>()
            .into();
        self.core.mark.style.bar_gradient = Some(stops);
        self
    }

    pub fn interval(mut self, interval: Interval) -> Self {
        self.core.mark.interval = Some(interval);
        self
    }
}

impl<'a> Bar<'a, Row> {
    pub fn vertical_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BarY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn vertical_x_col(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BarY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }

    pub fn horizontal_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BarX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn horizontal_y_col(
        data: impl IntoDataRef<'a, Item = Row>,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::BarX, data.into_data_ref());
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

    pub fn x1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x1 = Some(Accessor::column(col));
        self
    }

    pub fn x2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x2 = Some(Accessor::column(col));
        self
    }

    pub fn y1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y1 = Some(Accessor::column(col));
        self
    }

    pub fn y2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y2 = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Rect
// ---------------------------------------------------------------------------

/// Quantitative rectangle mark (`Rect::new`, `Rect::vertical`, `Rect::horizontal`).
pub struct Rect<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Rect);

impl<'a, T> Rect<'a, T> {
    /// Rectangle spanning `[x1, x2] × [y1, y2]`.
    pub fn new<X1: IntoValue, X2: IntoValue, Y1: IntoValue, Y2: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x1: impl Fn(&T) -> X1 + 'a,
        x2: impl Fn(&T) -> X2 + 'a,
        y1: impl Fn(&T) -> Y1 + 'a,
        y2: impl Fn(&T) -> Y2 + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Rect, data.into_data_ref());
        core.mat.x1 = Some(Accessor::from_fn(x1));
        core.mat.x2 = Some(Accessor::from_fn(x2));
        core.mat.y1 = Some(Accessor::from_fn(y1));
        core.mat.y2 = Some(Accessor::from_fn(y2));
        Self { core }
    }

    /// 2D rectangle layer (for 2D binning or partial interval bindings).
    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Rect, data.into_data_ref()),
        }
    }

    /// Vertical rectangle (`RectY`) over `x` (e.g. histograms with `.transform(Bin::auto())`
    /// or interval bars with `.interval(Interval::Day)`).
    pub fn vertical<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::RectY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// Vertical rectangle (`RectY`) from raw data.
    pub fn vertical_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::RectY, data.into_data_ref()),
        }
    }

    /// Horizontal rectangle (`RectX`) over `y`.
    pub fn horizontal<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::RectX, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Horizontal rectangle (`RectX`) from raw data.
    pub fn horizontal_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::RectX, data.into_data_ref()),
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

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.core.mark.style.corner_radius = radius;
        self
    }

    pub fn inset(mut self, px: f32) -> Self {
        self.core.mark.style.inset = Some(px);
        self
    }

    pub fn interval(mut self, interval: Interval) -> Self {
        self.core.mark.interval = Some(interval);
        self
    }
}

impl<'a> Rect<'a, Row> {
    pub fn vertical_col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::RectY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }

    pub fn vertical_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::RectY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn horizontal_col(
        data: impl IntoDataRef<'a, Item = Row>,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::RectX, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn horizontal_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::RectX, data.into_data_ref());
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

    pub fn x1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x1 = Some(Accessor::column(col));
        self
    }

    pub fn x2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x2 = Some(Accessor::column(col));
        self
    }

    pub fn y1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y1 = Some(Accessor::column(col));
        self
    }

    pub fn y2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y2 = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Cell
// ---------------------------------------------------------------------------

/// Discrete grid / heatmap cell mark (`Cell::new`, `Cell::x`, `Cell::y`).
pub struct Cell<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Cell);

impl Cell<'static, Row> {
    /// 1D strip of cells along `x` from plain values.
    pub fn x_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::CellX,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }

    /// 1D strip of cells along `y` from plain values.
    pub fn y_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::CellY,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> Cell<'a, T> {
    /// 2D heatmap cell at discrete `(x, y)`.
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Cell, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// 1D vertical stripe per `x`.
    pub fn x<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::CellX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// 1D horizontal stripe per `y`.
    pub fn y<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::CellY, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// 2D cells over `data` using default tuple channels (`"0"`, `"1"`).
    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Cell, data.into_data_ref()),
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

    pub fn inset(mut self, px: f32) -> Self {
        self.core.mark.style.inset = Some(px);
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.core.mark.style.corner_radius = radius;
        self
    }

    pub fn interval(mut self, interval: Interval) -> Self {
        self.core.mark.interval = Some(interval);
        self
    }
}

impl<'a> Cell<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Cell, data.into_data_ref());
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

    pub fn x_identity(mut self) -> Self {
        self.core.mat.x = Some(Accessor::ValueIdentity);
        self
    }

    pub fn y_identity(mut self) -> Self {
        self.core.mat.y = Some(Accessor::ValueIdentity);
        self
    }
}

// ---------------------------------------------------------------------------
// Rule
// ---------------------------------------------------------------------------

/// Vertical or horizontal reference / stem rule (`Rule::y(0.0)`, `Rule::x(0.0)`,
/// `Rule::x_from`, `Rule::y_from`).
pub struct Rule<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Rule);

impl Rule<'static, Row> {
    /// A single horizontal reference line at `y` (e.g. `Rule::y(0.0)`).
    pub fn y(value: impl IntoValue) -> Self {
        Self::y_values([value.into_value()])
    }

    /// A single vertical reference line at `x` (e.g. `Rule::x(0.0)`).
    pub fn x(value: impl IntoValue) -> Self {
        Self::x_values([value.into_value()])
    }

    /// Multiple horizontal reference lines at explicit `y` values.
    pub fn y_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::RuleY,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }

    /// Multiple vertical reference lines at explicit `x` values.
    pub fn x_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::RuleX,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> Rule<'a, T> {
    /// Data-driven vertical rules positioned at `x`.
    pub fn x_from<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::RuleX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// Data-driven vertical rules from raw data.
    pub fn x_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::RuleX, data.into_data_ref()),
        }
    }

    /// Data-driven horizontal rules positioned at `y`.
    pub fn y_from<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::RuleY, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// Data-driven horizontal rules from raw data.
    pub fn y_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::RuleY, data.into_data_ref()),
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

    pub fn marker_mid(mut self, marker: Marker) -> Self {
        self.core.mark.style.markers[1] = Some(marker);
        self
    }

    pub fn marker_end(mut self, marker: Marker) -> Self {
        self.core.mark.style.markers[2] = Some(marker);
        self
    }

    pub fn inset(mut self, px: f32) -> Self {
        self.core.mark.style.inset = Some(px);
        self
    }

    pub fn interval(mut self, interval: Interval) -> Self {
        self.core.mark.interval = Some(interval);
        self
    }
}

impl<'a> Rule<'a, Row> {
    pub fn x_col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::RuleX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }

    pub fn y_col(data: impl IntoDataRef<'a, Item = Row>, y: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::RuleY, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn x_set_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x = Some(Accessor::column(col));
        self
    }

    pub fn y_set_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y = Some(Accessor::column(col));
        self
    }

    pub fn x1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x1 = Some(Accessor::column(col));
        self
    }

    pub fn x2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.x2 = Some(Accessor::column(col));
        self
    }

    pub fn y1_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y1 = Some(Accessor::column(col));
        self
    }

    pub fn y2_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.y2 = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Tick
// ---------------------------------------------------------------------------

/// Short vertical or horizontal tick mark (`Tick::x`, `Tick::y`).
pub struct Tick<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Tick);

impl Tick<'static, Row> {
    /// 1D vertical ticks from plain values.
    pub fn x_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::TickX,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }

    /// 1D horizontal ticks from plain values.
    pub fn y_values<V: IntoValue>(values: impl IntoIterator<Item = V>) -> Self {
        Self {
            core: LayerCore::new(
                MarkKind::TickY,
                DataRef::Dataset(
                    Dataset::values_of(values.into_iter().map(IntoValue::into_value)),
                    Dataset::rows,
                ),
            ),
        }
    }
}

impl<'a, T> Tick<'a, T> {
    /// Vertical tick at `x` within discrete band `y`.
    pub fn x<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::TickX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// 1D vertical tick at `x` spanning the full height.
    pub fn x_only<X: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::TickX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        Self { core }
    }

    /// Horizontal tick at `y` within discrete band `x`.
    pub fn y<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::TickY, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    /// 1D horizontal tick at `y` spanning the full width.
    pub fn y_only<Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::TickY, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn inset(mut self, px: f32) -> Self {
        self.core.mark.style.inset = Some(px);
        self
    }
}

impl<'a> Tick<'a, Row> {
    pub fn x_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::TickX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn x_col(data: impl IntoDataRef<'a, Item = Row>, x: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::TickX, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        Self { core }
    }

    pub fn y_cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::TickY, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn y_col(data: impl IntoDataRef<'a, Item = Row>, y: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::TickY, data.into_data_ref());
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }

    pub fn x_identity(mut self) -> Self {
        self.core.mat.x = Some(Accessor::ValueIdentity);
        self
    }

    pub fn y_identity(mut self) -> Self {
        self.core.mat.y = Some(Accessor::ValueIdentity);
        self
    }
}

// ---------------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------------

/// Text label mark (`Text::new`, `Text::x`, `Text::y`, `Text::annotation`).
pub struct Text<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Text);

impl Text<'static, Row> {
    /// A static frame-anchored annotation (position with `.frame_anchor(FrameAnchor::TopLeft)`).
    pub fn annotation(text: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(
            MarkKind::Text,
            DataRef::Dataset(
                Dataset::values_of([Value::Text(text.into_shared())]),
                Dataset::rows,
            ),
        );
        core.mat.text = Some(Accessor::ValueIdentity);
        Self { core }
    }
}

impl<'a, T> Text<'a, T> {
    /// Positioned text labels at `(x, y)` where `text` returns any [`IntoValue`].
    pub fn new<X: IntoValue, Y: IntoValue, L: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
        text: impl Fn(&T) -> L + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Text, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        core.mat.text = Some(Accessor::from_fn(text));
        Self { core }
    }

    /// Positioned text labels at `(x, y)` reading a borrowed `&str` field (`|d| &d.name`).
    pub fn new_str<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
        text: impl Fn(&T) -> &str + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Text, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        core.mat.text = Some(Accessor::from_str_fn(text));
        Self { core }
    }

    /// 1D text labels laid along `x`.
    pub fn x<X: IntoValue, L: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        text: impl Fn(&T) -> L + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::TextX, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.text = Some(Accessor::from_fn(text));
        Self { core }
    }

    /// 1D text labels laid along `y`.
    pub fn y<Y: IntoValue, L: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        y: impl Fn(&T) -> Y + 'a,
        text: impl Fn(&T) -> L + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::TextY, data.into_data_ref());
        core.mat.y = Some(Accessor::from_fn(y));
        core.mat.text = Some(Accessor::from_fn(text));
        Self { core }
    }

    /// Text layer over `data` where position and/or text come from transforms (`GeoCentroid`, `TreeNode`, `Bin`).
    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Text, data.into_data_ref()),
        }
    }

    /// `TextX` over `data`.
    pub fn x_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::TextX, data.into_data_ref()),
        }
    }

    /// `TextY` over `data`.
    pub fn y_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::TextY, data.into_data_ref()),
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

    pub fn text_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.text = Some(Accessor::from_fn(f));
        self
    }

    pub fn text_str(mut self, f: impl Fn(&T) -> &str + 'a) -> Self {
        self.core.mat.text = Some(Accessor::from_str_fn(f));
        self
    }

    pub fn text_const(mut self, text: impl IntoSharedString) -> Self {
        self.core.mat.text = Some(Accessor::Constant(Value::Text(text.into_shared())));
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.core.mark.style.font_size = Some(size);
        self
    }

    pub fn font_size_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.font_size = Some(NumberBinding::Scaled(Accessor::from_fn(f)));
        self
    }

    pub fn font_weight(mut self, weight: u16) -> Self {
        self.core.mark.style.font_weight = Some(weight);
        self
    }

    pub fn font_variant(mut self, variant: FontVariant) -> Self {
        self.core.mark.style.font_variant = Some(variant.into_shared());
        self
    }

    pub fn italic(mut self) -> Self {
        self.core.mark.style.italic = true;
        self
    }

    pub fn anchor(mut self, anchor: TextAnchor) -> Self {
        self.core.mark.style.text_anchor = anchor;
        self.core.mark.style.text_anchor_set = true;
        self
    }

    pub fn line_anchor(mut self, anchor: LineAnchor) -> Self {
        self.core.mark.style.line_anchor = anchor;
        self.core.mark.style.line_anchor_set = true;
        self
    }

    pub fn frame_anchor(mut self, anchor: FrameAnchor) -> Self {
        self.core.mark.style.frame_anchor = Some(anchor);
        self
    }

    /// Wrap lines at `ems` em-widths.
    pub fn line_width(mut self, ems: f32) -> Self {
        self.core.mark.style.line_width = Some(ems);
        self
    }

    /// Rotate glyphs clockwise in degrees.
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.core.mark.style.text_rotate = degrees;
        self
    }

    /// Draw a crisp text halo behind glyphs (`Color::Background` adapts to dark/light mode).
    pub fn halo(mut self, color: impl Into<Color>, width: f32) -> Self {
        let color = color.into();
        self.core.mark.style.text_stroke_background = matches!(color, Color::Background);
        self.core.mark.style.text_stroke =
            Some(color.to_hsla().unwrap_or_else(nsh_core::prelude::Hsla::white));
        self.core.mark.style.text_stroke_width = width;
        self
    }

    /// Format non-text values using a d3-format / d3-time-format specifier or closure.
    pub fn format(mut self, format: impl Into<TickFormat>) -> Self {
        self.core.mark.text_format = Some(format.into());
        self
    }

    /// Constant radius in pixels (used when packing labels with [`Dodge`](crate::api::Dodge)).
    pub fn radius(mut self, px: f32) -> Self {
        self.core.mat.r = Some(NumberBinding::Constant(px));
        self
    }

    /// Per-datum radius channel (used when packing labels with [`Dodge`](crate::api::Dodge)).
    pub fn radius_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.r = Some(NumberBinding::Scaled(Accessor::from_fn(f)));
        self
    }

    pub fn interval(mut self, interval: Interval) -> Self {
        self.core.mark.interval = Some(interval);
        self
    }
}

impl<'a> Text<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
        text: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Text, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        core.mat.text = Some(Accessor::column(text));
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

    pub fn text_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.text = Some(Accessor::column(col));
        self
    }

    pub fn text_identity(mut self) -> Self {
        self.core.mat.text = Some(Accessor::ValueIdentity);
        self
    }

    pub fn x_identity(mut self) -> Self {
        self.core.mat.x = Some(Accessor::ValueIdentity);
        self
    }

    pub fn y_identity(mut self) -> Self {
        self.core.mat.y = Some(Accessor::ValueIdentity);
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

    pub fn font_size_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.font_size = Some(NumberBinding::Scaled(Accessor::column(col)));
        self
    }

    pub fn radius_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.r = Some(NumberBinding::Scaled(Accessor::column(col)));
        self
    }
}
