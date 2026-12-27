//! Scoped, strongly-typed plot layers organized by mark family.
//!
//! Each layer struct exposes only inherent methods that apply to that mark,
//! avoiding blanket trait pollution while still compiling directly into the
//! crate's unified rendering IR.

pub mod core;
pub mod directional;
pub mod furniture;
pub mod radial;
pub mod spatial;
pub mod stats;

pub use core::{Area, Bar, Cell, Line, Rect, Rule, Scatter, Text, Tick};
pub use directional::{Arrow, Link, Spike, Vector};
pub use furniture::{AxisMark, Crosshair, FacetAxisMark, Frame, GridMark, TipMark};
pub use radial::{Arc, Pie, Waffle};
pub use spatial::{
    Contour, DelaunayLink, DelaunayMesh, Geo, Hull, Image, Raster, Tree, Voronoi, VoronoiMesh,
};
pub use stats::{
    Bollinger, BoxPlot, Density, Difference, Hexbin, Hexgrid, Histogram, LinearRegression, Violin,
};

use crate::api::data::{DataRef, Materializer};
use crate::api::plot::Plot;
use crate::mark::{Mark, MarkKind};

/// Anything that can be added to a [`Plot`] via [`Plot::layer`].
pub trait Layer {
    /// Materialize this layer into an internal [`Mark`].
    fn into_mark(self) -> Mark;

    /// Render this layer as a standalone [`Plot`].
    fn into_plot(self) -> Plot
    where
        Self: Sized,
    {
        Plot::new().layer(self)
    }
}

impl Layer for Mark {
    fn into_mark(self) -> Mark {
        self
    }
}

/// Shared internal state for a typed data-backed layer builder.
pub(crate) struct LayerCore<'a, T> {
    pub mark: Mark,
    pub mat: Materializer<'a, T>,
}

impl<'a, T> LayerCore<'a, T> {
    pub fn new(kind: MarkKind, data: DataRef<'a, T>) -> Self {
        Self {
            mark: Mark::new(kind),
            mat: Materializer::with_data(data),
        }
    }

    pub fn into_mark(mut self) -> Mark {
        self.mat.apply(&mut self.mark);
        self.mark
    }
}

/// Implements the universal inherent methods shared by data-backed layers
/// (`fill`, `stroke`, `opacity`, `series_by`, `facet_x`/`facet_y`, `filter`,
/// `sort_by`, `transform`, `sort_domain`, `tip`, `pointer`, `into_plot`, etc.),
/// plus dynamic `*_col` column methods scoped exclusively to `Row` / `Dataset`,
/// plus `impl Layer`.
macro_rules! impl_data_layer {
    ($ty:ident) => {
        impl<'a, T> $ty<'a, T> {
            /// Set a constant fill [`Color`](crate::api::Color).
            pub fn fill(mut self, color: impl Into<crate::api::Color>) -> Self {
                self.core.mat.fill = Some(crate::api::data::ColorBinding::Constant(color.into()));
                self
            }

            /// Encode fill color from data through the plot's color scale.
            pub fn fill_by<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.fill = Some(crate::api::data::ColorBinding::Scaled(
                    crate::api::data::Accessor::from_fn(f),
                ));
                self
            }

            /// Encode fill color from a borrowed `&str` field through the plot's color scale.
            pub fn fill_by_str(mut self, f: impl Fn(&T) -> &str + 'a) -> Self {
                self.core.mat.fill = Some(crate::api::data::ColorBinding::Scaled(
                    crate::api::data::Accessor::from_str_fn(f),
                ));
                self
            }

            /// Compute a direct per-datum fill [`Color`](crate::api::Color) (bypasses color scale).
            pub fn fill_fn<C: Into<crate::api::Color>>(
                mut self,
                f: impl Fn(&T) -> C + 'a,
            ) -> Self {
                self.core.mat.fill = Some(crate::api::data::ColorBinding::Direct(Box::new(
                    move |row| f(row).into(),
                )));
                self
            }

            /// Set a constant stroke [`Color`](crate::api::Color).
            pub fn stroke(mut self, color: impl Into<crate::api::Color>) -> Self {
                self.core.mat.stroke = Some(crate::api::data::ColorBinding::Constant(color.into()));
                self
            }

            /// Encode stroke color from data through the plot's color scale.
            pub fn stroke_by<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.stroke = Some(crate::api::data::ColorBinding::Scaled(
                    crate::api::data::Accessor::from_fn(f),
                ));
                self
            }

            /// Encode stroke color from a borrowed `&str` field through the plot's color scale.
            pub fn stroke_by_str(mut self, f: impl Fn(&T) -> &str + 'a) -> Self {
                self.core.mat.stroke = Some(crate::api::data::ColorBinding::Scaled(
                    crate::api::data::Accessor::from_str_fn(f),
                ));
                self
            }

            /// Compute a direct per-datum stroke [`Color`](crate::api::Color) (bypasses color scale).
            pub fn stroke_fn<C: Into<crate::api::Color>>(
                mut self,
                f: impl Fn(&T) -> C + 'a,
            ) -> Self {
                self.core.mat.stroke = Some(crate::api::data::ColorBinding::Direct(Box::new(
                    move |row| f(row).into(),
                )));
                self
            }

            /// Set a constant stroke width in pixels.
            pub fn stroke_width(mut self, width: f32) -> Self {
                self.core.mark.style.stroke_width = width;
                self
            }

            /// Encode stroke width per datum.
            pub fn stroke_width_by<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.stroke_width = Some(crate::api::data::NumberBinding::Scaled(
                    crate::api::data::Accessor::from_fn(f),
                ));
                self
            }

            /// Set a constant fill opacity (`0.0..=1.0`).
            pub fn fill_opacity(mut self, opacity: f32) -> Self {
                self.core.mark.style.fill_opacity = opacity;
                self
            }

            /// Encode fill opacity per datum.
            pub fn fill_opacity_by<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.fill_opacity = Some(crate::api::data::NumberBinding::Scaled(
                    crate::api::data::Accessor::from_fn(f),
                ));
                self
            }

            /// Set a constant stroke opacity (`0.0..=1.0`).
            pub fn stroke_opacity(mut self, opacity: f32) -> Self {
                self.core.mark.style.stroke_opacity = opacity;
                self
            }

            /// Encode stroke opacity per datum.
            pub fn stroke_opacity_by<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.stroke_opacity = Some(crate::api::data::NumberBinding::Scaled(
                    crate::api::data::Accessor::from_fn(f),
                ));
                self
            }

            /// Set overall opacity (`0.0..=1.0`).
            pub fn opacity(mut self, opacity: f32) -> Self {
                self.core.mat.opacity = Some(crate::api::data::NumberBinding::Constant(opacity));
                self
            }

            /// Encode overall opacity from data through the opacity scale.
            pub fn opacity_by<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.opacity = Some(crate::api::data::NumberBinding::Scaled(
                    crate::api::data::Accessor::from_fn(f),
                ));
                self
            }

            /// Compute literal per-datum opacity (`0.0..=1.0`, bypasses opacity scale).
            pub fn opacity_fn(mut self, f: impl Fn(&T) -> f32 + 'a) -> Self {
                self.core.mat.opacity = Some(crate::api::data::NumberBinding::Direct(Box::new(f)));
                self
            }

            /// Set the grouping / series channel (`z`).
            pub fn series_by<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.z = Some(crate::api::data::Accessor::from_fn(f));
                self
            }

            /// Set the grouping / series channel (`z`) from a borrowed `&str` field.
            pub fn series_by_str(mut self, f: impl Fn(&T) -> &str + 'a) -> Self {
                self.core.mat.z = Some(crate::api::data::Accessor::from_str_fn(f));
                self
            }

            /// Suppress any implicit series grouping (`z: null`), keeping all rows in one group.
            pub fn series_none(mut self) -> Self {
                self.core.mat.z = Some(crate::api::data::Accessor::Constant(
                    crate::value::Value::Null,
                ));
                self
            }

            /// Assign every row of this layer to a constant series value.
            pub fn series_const(mut self, value: impl crate::api::data::IntoValue) -> Self {
                self.core.mat.z = Some(crate::api::data::Accessor::Constant(value.into_value()));
                self
            }

            /// Split this layer into horizontal facet columns (`fx`).
            pub fn facet_x<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.fx = Some(crate::api::data::Accessor::from_fn(f));
                self
            }

            /// Split this layer into vertical facet rows (`fy`).
            pub fn facet_y<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.fy = Some(crate::api::data::Accessor::from_fn(f));
                self
            }

            /// Pin this layer to a single horizontal facet value.
            pub fn facet_x_const(mut self, value: impl crate::api::data::IntoValue) -> Self {
                self.core.mat.fx = Some(crate::api::data::Accessor::Constant(value.into_value()));
                self
            }

            /// Pin this layer to a single vertical facet value.
            pub fn facet_y_const(mut self, value: impl crate::api::data::IntoValue) -> Self {
                self.core.mat.fy = Some(crate::api::data::Accessor::Constant(value.into_value()));
                self
            }

            /// Canvas composite blend mode (e.g. `BlendMode::Multiply`, `BlendMode::Screen`).
            pub fn blend_mode(mut self, mode: crate::mark::BlendMode) -> Self {
                self.core.mark.style.mix_blend_mode = Some(mode);
                self
            }

            /// Clip geometry to the plot frame.
            pub fn clip(mut self, clip: bool) -> Self {
                self.core.mark.style.clip = clip;
                self
            }

            /// Clip geometry to the projected geographic sphere.
            pub fn clip_sphere(mut self) -> Self {
                self.core.mark.style.clip_sphere = true;
                self
            }

            /// Keep only rows matching `predicate` (filtered rows still contribute to domains).
            pub fn filter(mut self, predicate: impl Fn(&T) -> bool + 'a) -> Self {
                self.core.mat.filter = Some(crate::api::data::TypedFilter(Box::new(predicate)));
                self
            }

            /// Sort rows ascending by a key closure.
            pub fn sort_by<V: crate::api::data::IntoValue>(
                mut self,
                key: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.sort = Some(crate::api::data::TypedSort {
                    key: crate::api::data::Accessor::from_fn(key),
                    descending: false,
                });
                self
            }

            /// Sort rows descending by a key closure.
            pub fn sort_desc_by<V: crate::api::data::IntoValue>(
                mut self,
                key: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.sort = Some(crate::api::data::TypedSort {
                    key: crate::api::data::Accessor::from_fn(key),
                    descending: true,
                });
                self
            }

            /// Reverse the row drawing order.
            pub fn reverse(mut self) -> Self {
                let mut config = self.core.mark.sort.take().unwrap_or_default();
                config.reverse = !config.reverse;
                self.core.mark.sort = Some(config);
                self
            }

            /// Deterministically shuffle row drawing order with `seed`.
            pub fn shuffle(mut self, seed: u64) -> Self {
                self.core.mark.shuffle = Some(seed);
                self
            }

            /// Apply a composable [`Transform`](crate::api::Transform) (`Bin`, `Group`, `Stack`,
            /// `Window`, `Normalize`, `Select`, `Dodge`, `Shift`, `Map`, …).
            pub fn transform(mut self, transform: impl crate::api::Transform) -> Self {
                transform.apply(&mut self.core.mark);
                self
            }

            /// Order an ordinal scale domain using a [`SortDomain`](crate::api::SortDomain) rule.
            pub fn sort_domain(mut self, sort: crate::api::SortDomain) -> Self {
                self.core.mark.domain_sort.push(sort.into_domain_sort());
                self
            }

            /// Attach an interactive pointer-driven tooltip callout (`Tip::auto()`, `Tip::x()`, …).
            pub fn tip(mut self, tip: crate::api::Tip) -> Self {
                self.core.mark.tip_option = Some(tip.into_option());
                self
            }

            /// Bind per-datum tooltip title text.
            pub fn tip_title<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.title = Some(crate::api::data::Accessor::from_fn(f));
                self
            }

            /// Format a named field inside interactive tips.
            pub fn tip_format(
                mut self,
                field: impl crate::table::IntoSharedString,
                format: impl Into<crate::options::TickFormat>,
            ) -> Self {
                self.core.mark.tip_format.push((
                    field.into_shared(),
                    crate::mark::TipFormatEntry::Format(format.into()),
                ));
                self
            }

            /// Hide a named field from interactive tips.
            pub fn tip_hide(mut self, field: impl crate::table::IntoSharedString) -> Self {
                self.core
                    .mark
                    .tip_format
                    .push((field.into_shared(), crate::mark::TipFormatEntry::Hide));
                self
            }

            /// Register an extra named channel displayed in interactive tips.
            pub fn channel<V: crate::api::data::IntoValue>(
                mut self,
                label: impl crate::table::IntoSharedString,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.extra.push((
                    label.into_shared(),
                    crate::api::data::Accessor::from_fn(f),
                ));
                self
            }

            /// Set the layer's legend / tooltip title.
            pub fn title(mut self, title: impl crate::table::IntoSharedString) -> Self {
                self.core.mark.title = Some(title.into_shared());
                self
            }

            /// Dynamically render only the datum nearest to the pointer (2D distance).
            pub fn pointer(mut self) -> Self {
                self.core.mark.pointer = Some(crate::mark::PointerConfig::new(
                    crate::mark::PointerMode::XY,
                ));
                self
            }

            /// Dynamically render only the datum nearest to the pointer along `x`.
            pub fn pointer_x(mut self) -> Self {
                self.core.mark.pointer = Some(crate::mark::PointerConfig::new(
                    crate::mark::PointerMode::X,
                ));
                self
            }

            /// Dynamically render only the datum nearest to the pointer along `y`.
            pub fn pointer_y(mut self) -> Self {
                self.core.mark.pointer = Some(crate::mark::PointerConfig::new(
                    crate::mark::PointerMode::Y,
                ));
                self
            }

            /// Override pointer target `x` channel (`px`).
            pub fn pointer_x_by<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.px = Some(crate::api::data::Accessor::from_fn(f));
                self
            }

            /// Override pointer target `y` channel (`py`).
            pub fn pointer_y_by<V: crate::api::data::IntoValue>(
                mut self,
                f: impl Fn(&T) -> V + 'a,
            ) -> Self {
                self.core.mat.py = Some(crate::api::data::Accessor::from_fn(f));
                self
            }

            /// Maximum pointer snap radius in pixels (default: `40.0`).
            pub fn max_radius(mut self, radius: f32) -> Self {
                if let Some(p) = &mut self.core.mark.pointer {
                    p.max_radius = radius;
                }
                if let Some(t) = &mut self.core.mark.tip_option {
                    t.max_radius = radius;
                }
                self
            }

            /// Pixel offset `(dx, dy)` applied to this mark.
            pub fn offset(mut self, dx: f32, dy: f32) -> Self {
                self.core.mark.style.dx = dx;
                self.core.mark.style.dy = dy;
                self
            }

            /// Horizontal pixel offset.
            pub fn dx(mut self, dx: f32) -> Self {
                self.core.mark.style.dx = dx;
                self
            }

            /// Vertical pixel offset.
            pub fn dy(mut self, dy: f32) -> Self {
                self.core.mark.style.dy = dy;
                self
            }

            /// Run a custom dataset initializer before channel resolution.
            pub fn initializer(mut self, f: impl Fn(&mut crate::table::Dataset) + 'static) -> Self {
                self.core.mark.initializer =
                    Some(crate::mark::DatasetInitializer(std::rc::Rc::new(f)));
                self
            }

            /// Render this layer alone as a [`Plot`](crate::api::Plot).
            pub fn into_plot(self) -> crate::api::Plot {
                crate::api::Plot::new().layer(self)
            }
        }

        /// Zero-copy named-column bindings for dynamic [`Dataset`](crate::table::Dataset) / [`Row`](crate::api::Row) data.
        impl<'a> $ty<'a, crate::api::data::Row> {
            /// Encode fill color from a named [`Dataset`](crate::table::Dataset) column.
            pub fn fill_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.fill = Some(crate::api::data::ColorBinding::Scaled(
                    crate::api::data::Accessor::column(col),
                ));
                self
            }

            /// Encode fill color from plain value datasets (`$value`).
            pub fn fill_identity(mut self) -> Self {
                self.core.mat.fill = Some(crate::api::data::ColorBinding::Scaled(
                    crate::api::data::Accessor::ValueIdentity,
                ));
                self
            }

            /// Encode stroke color from a named [`Dataset`](crate::table::Dataset) column.
            pub fn stroke_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.stroke = Some(crate::api::data::ColorBinding::Scaled(
                    crate::api::data::Accessor::column(col),
                ));
                self
            }

            /// Encode stroke width from a named column.
            pub fn stroke_width_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.stroke_width = Some(crate::api::data::NumberBinding::Scaled(
                    crate::api::data::Accessor::column(col),
                ));
                self
            }

            /// Encode fill opacity from a named column.
            pub fn fill_opacity_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.fill_opacity = Some(crate::api::data::NumberBinding::Scaled(
                    crate::api::data::Accessor::column(col),
                ));
                self
            }

            /// Encode stroke opacity from a named column.
            pub fn stroke_opacity_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.stroke_opacity = Some(crate::api::data::NumberBinding::Scaled(
                    crate::api::data::Accessor::column(col),
                ));
                self
            }

            /// Encode opacity from a named column.
            pub fn opacity_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.opacity = Some(crate::api::data::NumberBinding::Scaled(
                    crate::api::data::Accessor::column(col),
                ));
                self
            }

            /// Set series (`z`) from a named column.
            pub fn series_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.z = Some(crate::api::data::Accessor::column(col));
                self
            }

            /// Split into horizontal facet columns from a named column.
            pub fn facet_x_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.fx = Some(crate::api::data::Accessor::column(col));
                self
            }

            /// Split into vertical facet rows from a named column.
            pub fn facet_y_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.fy = Some(crate::api::data::Accessor::column(col));
                self
            }

            /// Sort rows ascending by a named column.
            pub fn sort_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.sort = Some(crate::api::data::TypedSort {
                    key: crate::api::data::Accessor::column(col),
                    descending: false,
                });
                self
            }

            /// Sort rows descending by a named column.
            pub fn sort_desc_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.sort = Some(crate::api::data::TypedSort {
                    key: crate::api::data::Accessor::column(col),
                    descending: true,
                });
                self
            }

            /// Bind per-datum tooltip title from a named column.
            pub fn tip_title_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.title = Some(crate::api::data::Accessor::column(col));
                self
            }

            /// Register an extra named tip channel from a named column.
            pub fn channel_col(
                mut self,
                label: impl crate::table::IntoSharedString,
                col: impl crate::table::IntoSharedString,
            ) -> Self {
                self.core.mat.extra.push((
                    label.into_shared(),
                    crate::api::data::Accessor::column(col),
                ));
                self
            }

            /// Override pointer target `x` from a named column.
            pub fn pointer_x_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.px = Some(crate::api::data::Accessor::column(col));
                self
            }

            /// Override pointer target `y` from a named column.
            pub fn pointer_y_col(mut self, col: impl crate::table::IntoSharedString) -> Self {
                self.core.mat.py = Some(crate::api::data::Accessor::column(col));
                self
            }
        }

        impl<'a, T> crate::api::layers::Layer for $ty<'a, T> {
            fn into_mark(self) -> crate::mark::Mark {
                self.core.into_mark()
            }
        }
    };
}

pub(crate) use impl_data_layer;
