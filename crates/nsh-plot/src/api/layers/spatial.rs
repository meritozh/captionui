//! Spatial, hierarchical, raster, media, and computational-geometry marks:
//! [`Geo`], [`Raster`], [`Contour`], [`Tree`], [`Image`],
//! [`DelaunayLink`], [`DelaunayMesh`], [`Voronoi`], [`VoronoiMesh`], [`Hull`].

use std::rc::Rc;
use std::sync::Arc;

use crate::PlotImage;
use crate::api::data::{Accessor, DataRef, IntoDataRef, IntoValue, Row};
use crate::api::layers::{LayerCore, impl_data_layer};
use crate::geo::Geometry;
use crate::hierarchy::{TreeLayout, TreeSpec};
use crate::mark::{Curve, MarkKind};
use crate::projection::Projection;
use crate::raster::{ContourThresholds, ImageRendering, Interpolate};
use crate::table::{Dataset, IntoSharedString, Table};
use crate::value::Value;

// ---------------------------------------------------------------------------
// Geo
// ---------------------------------------------------------------------------

/// Geographic geometry mark (`Geo::new`, `Geo::shape`, `Geo::sphere`, `Geo::graticule`).
pub struct Geo<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Geo);

impl Geo<'static, Row> {
    /// Draw a single [`Geometry`] shape (e.g. a country outline or `Geometry::Sphere`).
    pub fn shape(geometry: Geometry) -> Self {
        let ds = Dataset::new([Table::empty().with("geometry", Value::Geo(Rc::new(geometry)))]);
        Self {
            core: LayerCore::new(MarkKind::Geo, DataRef::Dataset(ds, Dataset::rows)),
        }
    }

    /// Draw the projected Earth sphere outline (`Geometry::Sphere`).
    pub fn sphere() -> Self {
        Self::shape(Geometry::Sphere)
    }

    /// Draw a default 10° lon/lat graticule (`geo::graticule()`).
    pub fn graticule() -> Self {
        Self::shape(crate::geo::graticule())
    }
}

impl<'a, T> Geo<'a, T> {
    /// Geographic mark over `data` (reads `"geometry"` by default for `Dataset`,
    /// or bind a custom geometry channel via `.geometry(...)`).
    pub fn new(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Geo, data.into_data_ref()),
        }
    }

    /// Bind a custom geometry channel (`Rc<Geometry>` or `Geometry`).
    pub fn geometry<G: IntoValue>(mut self, f: impl Fn(&T) -> G + 'a) -> Self {
        self.core.mat.path = Some(Accessor::from_fn(f));
        self
    }

    /// Set a mark-level equirectangular projection.
    pub fn projection(mut self, projection: Projection) -> Self {
        self.core.mark.projection = Some(projection);
        self
    }

    /// Append a closed `(lon, lat)` degree ring directly.
    pub fn ring(mut self, ring: Vec<(f64, f64)>) -> Self {
        self.core
            .mark
            .geo_geometry
            .get_or_insert_with(Vec::new)
            .push(ring);
        self
    }

    /// Constant point radius in pixels (for GeoJSON `Point` / `MultiPoint` geometries).
    pub fn radius(mut self, px: f32) -> Self {
        self.core.mat.r = Some(crate::api::data::NumberBinding::Constant(px));
        self
    }

    /// Scale GeoJSON point radius from data.
    pub fn radius_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.r = Some(crate::api::data::NumberBinding::Scaled(Accessor::from_fn(f)));
        self
    }

    /// Parse polygons from a GeoJSON string directly.
    pub fn geojson(mut self, text: &str) -> Self {
        if let Ok(rings) = crate::projection::geojson_rings(text) {
            self.core
                .mark
                .geo_geometry
                .get_or_insert_with(Vec::new)
                .extend(rings);
        }
        self
    }
}

impl<'a> Geo<'a, Row> {
    pub fn geometry_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.path = Some(Accessor::column(col));
        self
    }

    pub fn radius_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.r = Some(crate::api::data::NumberBinding::Scaled(Accessor::column(col)));
        self
    }
}

// ---------------------------------------------------------------------------
// Raster & Contour
// ---------------------------------------------------------------------------

/// Pixel-grid raster mark (`Raster::new`, `Raster::from_grid`, `Raster::sample`).
pub struct Raster<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Raster);

impl Raster<'static, Row> {
    /// Raster sampled continuously from an analytic function `f(x, y) -> f64`.
    pub fn sample(f: impl Fn(f64, f64) -> f64 + 'static) -> Self {
        let mut core = LayerCore::new(MarkKind::Raster, DataRef::Empty);
        core.mark.raster.get_or_insert_with(Default::default).function =
            Some(Rc::new(move |x, y| Value::number(f(x, y))));
        Self { core }
    }

    /// Raster from a dense row-major array of values with grid dimensions `(width, height)`.
    pub fn from_grid<V: IntoValue>(
        values: impl IntoIterator<Item = V>,
        width: usize,
        height: usize,
    ) -> Self {
        let ds = Dataset::values_of(values.into_iter().map(IntoValue::into_value));
        let mut core = LayerCore::new(MarkKind::Raster, DataRef::Dataset(ds, Dataset::rows));
        core.mark.raster.get_or_insert_with(Default::default).size = Some((width, height));
        Self { core }
    }
}

impl<'a, T> Raster<'a, T> {
    /// Raster interpolated from scattered `(x, y)` samples.
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Raster, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Raster, data.into_data_ref()),
        }
    }

    pub fn grid(mut self, width: usize, height: usize) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .size = Some((width, height));
        self
    }

    pub fn interpolate(mut self, method: Interpolate) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .interpolate = Some(method);
        self
    }

    pub fn rendering(mut self, mode: ImageRendering) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .image_rendering = mode;
        self
    }

    pub fn blur(mut self, radius: f64) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .blur = radius;
        self
    }

    pub fn bounds(mut self, x1: impl IntoValue, x2: impl IntoValue, y1: impl IntoValue, y2: impl IntoValue) -> Self {
        self.core.mat.x1 = Some(Accessor::Constant(x1.into_value()));
        self.core.mat.x2 = Some(Accessor::Constant(x2.into_value()));
        self.core.mat.y1 = Some(Accessor::Constant(y1.into_value()));
        self.core.mat.y2 = Some(Accessor::Constant(y2.into_value()));
        self
    }
}

impl<'a> Raster<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Raster, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }
}

/// Isoband / contour-line mark (`Contour::new`, `Contour::from_grid`, `Contour::sample`).
pub struct Contour<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Contour);

impl Contour<'static, Row> {
    /// Contours sampled from an analytic function `f(x, y) -> f64`.
    pub fn sample(f: impl Fn(f64, f64) -> f64 + 'static) -> Self {
        let mut core = LayerCore::new(MarkKind::Contour, DataRef::Empty);
        core.mark.raster.get_or_insert_with(Default::default).function =
            Some(Rc::new(move |x, y| Value::number(f(x, y))));
        Self { core }
    }

    /// Contours from a dense row-major grid `(width, height)`.
    pub fn from_grid<V: IntoValue>(
        values: impl IntoIterator<Item = V>,
        width: usize,
        height: usize,
    ) -> Self {
        let ds = Dataset::values_of(values.into_iter().map(IntoValue::into_value));
        let mut core = LayerCore::new(MarkKind::Contour, DataRef::Dataset(ds, Dataset::rows));
        core.mark.raster.get_or_insert_with(Default::default).size = Some((width, height));
        Self { core }
    }
}

impl<'a, T> Contour<'a, T> {
    /// Contours interpolated from scattered `(x, y)` samples.
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Contour, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Contour, data.into_data_ref()),
        }
    }

    pub fn grid(mut self, width: usize, height: usize) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .size = Some((width, height));
        self
    }

    pub fn interpolate(mut self, method: Interpolate) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .interpolate = Some(method);
        self
    }

    pub fn blur(mut self, radius: f64) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .blur = radius;
        self
    }

    pub fn thresholds(mut self, count: usize) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .thresholds = Some(ContourThresholds::Count(count));
        self
    }

    pub fn threshold_values(mut self, values: impl IntoIterator<Item = f64>) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .thresholds = Some(ContourThresholds::Values(values.into_iter().collect()));
        self
    }

    pub fn threshold_interval(mut self, step: f64) -> Self {
        self.core
            .mark
            .raster
            .get_or_insert_with(Default::default)
            .thresholds = Some(ContourThresholds::Interval(step));
        self
    }

    pub fn bounds(mut self, x1: impl IntoValue, x2: impl IntoValue, y1: impl IntoValue, y2: impl IntoValue) -> Self {
        self.core.mat.x1 = Some(Accessor::Constant(x1.into_value()));
        self.core.mat.x2 = Some(Accessor::Constant(x2.into_value()));
        self.core.mat.y1 = Some(Accessor::Constant(y1.into_value()));
        self.core.mat.y2 = Some(Accessor::Constant(y2.into_value()));
        self
    }
}

impl<'a> Contour<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Contour, data.into_data_ref());
        core.mat.x = Some(Accessor::column(x));
        core.mat.y = Some(Accessor::column(y));
        Self { core }
    }
}

// ---------------------------------------------------------------------------
// Tree (Tidy / Cluster)
// ---------------------------------------------------------------------------

/// Composite tree / dendrogram diagram (`Tree::tidy`, `Tree::cluster`).
pub struct Tree<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Tree);

impl<'a, T> Tree<'a, T> {
    /// Tidy Reingold-Tilford tree layout over slash-separated hierarchy paths.
    pub fn tidy<P: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        path: impl Fn(&T) -> P + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Tree, data.into_data_ref());
        core.mat.path = Some(Accessor::from_fn(path));
        core.mark.tree = Some((TreeSpec::default(), false));
        Self { core }
    }

    /// Cluster dendrogram layout (all leaves aligned).
    pub fn cluster<P: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        path: impl Fn(&T) -> P + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Tree, data.into_data_ref());
        core.mat.path = Some(Accessor::from_fn(path));
        core.mark.tree = Some((
            TreeSpec {
                layout: TreeLayout::Cluster,
                ..Default::default()
            },
            false,
        ));
        Self { core }
    }

    /// Configure the tree with an explicit [`TreeSpec`].
    pub fn with_spec(data: impl IntoDataRef<'a, Item = T>, spec: TreeSpec) -> Self {
        let mut core = LayerCore::new(MarkKind::Tree, data.into_data_ref());
        core.mark.tree = Some((spec, false));
        Self { core }
    }

    /// Set the tree layout specification.
    pub fn spec(mut self, spec: TreeSpec) -> Self {
        self.core.mark.tree = Some((spec, false));
        self
    }

    pub fn curve(mut self, curve: Curve) -> Self {
        self.core.mark.style.curve = curve;
        self
    }

    pub fn text_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.text = Some(Accessor::from_fn(f));
        self
    }

    /// Set the node label halo color and stroke width.
    pub fn halo(mut self, color: impl Into<crate::api::Color>, width: f32) -> Self {
        let color = color.into();
        self.core.mark.style.text_stroke_background = matches!(color, crate::api::Color::Background);
        self.core.mark.style.text_stroke =
            Some(color.to_hsla().unwrap_or_else(nsh_core::prelude::Hsla::white));
        self.core.mark.style.text_stroke_width = width;
        self
    }

    /// Disable the default background halo behind tree node labels.
    pub fn no_halo(mut self) -> Self {
        self.core.mark.style.text_stroke_background = false;
        self.core.mark.style.text_stroke = Some(nsh_core::prelude::Hsla::transparent_black());
        self
    }
}

impl<'a> Tree<'a, Row> {
    pub fn tidy_col(data: impl IntoDataRef<'a, Item = Row>, path: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::Tree, data.into_data_ref());
        core.mat.path = Some(Accessor::column(path));
        core.mark.tree = Some((TreeSpec::default(), false));
        Self { core }
    }

    pub fn cluster_col(data: impl IntoDataRef<'a, Item = Row>, path: impl IntoSharedString) -> Self {
        let mut core = LayerCore::new(MarkKind::Tree, data.into_data_ref());
        core.mat.path = Some(Accessor::column(path));
        core.mark.tree = Some((
            TreeSpec {
                layout: TreeLayout::Cluster,
                ..Default::default()
            },
            false,
        ));
        Self { core }
    }

    pub fn text_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.text = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Image
// ---------------------------------------------------------------------------

/// Positioned raster image / avatar mark (`Image::new`).
pub struct Image<'a, T> {
    core: LayerCore<'a, T>,
}

impl_data_layer!(Image);

impl<'a, T> Image<'a, T> {
    pub fn new<X: IntoValue, Y: IntoValue>(
        data: impl IntoDataRef<'a, Item = T>,
        x: impl Fn(&T) -> X + 'a,
        y: impl Fn(&T) -> Y + 'a,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Image, data.into_data_ref());
        core.mat.x = Some(Accessor::from_fn(x));
        core.mat.y = Some(Accessor::from_fn(y));
        Self { core }
    }

    pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
        Self {
            core: LayerCore::new(MarkKind::Image, data.into_data_ref()),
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

    /// Shared static image drawn at every datum.
    pub fn image(mut self, image: Arc<PlotImage>) -> Self {
        self.core.mark.image = Some(image);
        self
    }

    /// Per-datum image URI channel (`asset:/...`, `data:...`, or URL).
    pub fn src_by<V: IntoValue>(mut self, f: impl Fn(&T) -> V + 'a) -> Self {
        self.core.mat.src = Some(Accessor::from_fn(f));
        self
    }

    pub fn width(mut self, px: f32) -> Self {
        self.core.mark.style.image_size[0] = Some(px);
        self
    }

    pub fn height(mut self, px: f32) -> Self {
        self.core.mark.style.image_size[1] = Some(px);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.core.mark.style.image_size = [Some(width), Some(height)];
        self
    }

    pub fn radius(mut self, px: f32) -> Self {
        self.core.mat.r = Some(crate::api::data::NumberBinding::Constant(px));
        self
    }

    pub fn preserve_aspect_ratio(mut self, value: impl IntoSharedString) -> Self {
        self.core.mark.style.preserve_aspect_ratio = Some(value.into_shared());
        self
    }
}

impl<'a> Image<'a, Row> {
    pub fn cols(
        data: impl IntoDataRef<'a, Item = Row>,
        x: impl IntoSharedString,
        y: impl IntoSharedString,
    ) -> Self {
        let mut core = LayerCore::new(MarkKind::Image, data.into_data_ref());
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

    pub fn src_col(mut self, col: impl IntoSharedString) -> Self {
        self.core.mat.src = Some(Accessor::column(col));
        self
    }
}

// ---------------------------------------------------------------------------
// Delaunay, Voronoi & Convex Hull
// ---------------------------------------------------------------------------

macro_rules! impl_delaunay_mark {
    ($(#[$meta:meta])* $name:ident, $kind:ident) => {
        $(#[$meta])*
        pub struct $name<'a, T> {
            core: LayerCore<'a, T>,
        }

        impl_data_layer!($name);

        impl<'a, T> $name<'a, T> {
            pub fn new<X: IntoValue, Y: IntoValue>(
                data: impl IntoDataRef<'a, Item = T>,
                x: impl Fn(&T) -> X + 'a,
                y: impl Fn(&T) -> Y + 'a,
            ) -> Self {
                let mut core = LayerCore::new(MarkKind::$kind, data.into_data_ref());
                core.mat.x = Some(Accessor::from_fn(x));
                core.mat.y = Some(Accessor::from_fn(y));
                Self { core }
            }

            pub fn from_data(data: impl IntoDataRef<'a, Item = T>) -> Self {
                Self {
                    core: LayerCore::new(MarkKind::$kind, data.into_data_ref()),
                }
            }

            pub fn x<X: IntoValue>(
                data: impl IntoDataRef<'a, Item = T>,
                x: impl Fn(&T) -> X + 'a,
            ) -> Self {
                let mut core = LayerCore::new(MarkKind::$kind, data.into_data_ref());
                core.mat.x = Some(Accessor::from_fn(x));
                Self { core }
            }

            pub fn y<Y: IntoValue>(
                data: impl IntoDataRef<'a, Item = T>,
                y: impl Fn(&T) -> Y + 'a,
            ) -> Self {
                let mut core = LayerCore::new(MarkKind::$kind, data.into_data_ref());
                core.mat.y = Some(Accessor::from_fn(y));
                Self { core }
            }
        }

        impl<'a> $name<'a, Row> {
            pub fn cols(
                data: impl IntoDataRef<'a, Item = Row>,
                x: impl IntoSharedString,
                y: impl IntoSharedString,
            ) -> Self {
                let mut core = LayerCore::new(MarkKind::$kind, data.into_data_ref());
                core.mat.x = Some(Accessor::column(x));
                core.mat.y = Some(Accessor::column(y));
                Self { core }
            }

            pub fn x_col(
                data: impl IntoDataRef<'a, Item = Row>,
                x: impl IntoSharedString,
            ) -> Self {
                let mut core = LayerCore::new(MarkKind::$kind, data.into_data_ref());
                core.mat.x = Some(Accessor::column(x));
                Self { core }
            }

            pub fn y_col(
                data: impl IntoDataRef<'a, Item = Row>,
                y: impl IntoSharedString,
            ) -> Self {
                let mut core = LayerCore::new(MarkKind::$kind, data.into_data_ref());
                core.mat.y = Some(Accessor::column(y));
                Self { core }
            }
        }
    };
}

impl_delaunay_mark!(
    /// Individual edges of the Delaunay triangulation.
    DelaunayLink,
    DelaunayLink
);
impl_delaunay_mark!(
    /// Single unified mesh of the Delaunay triangulation.
    DelaunayMesh,
    DelaunayMesh
);
impl_delaunay_mark!(
    /// One Voronoi polygon cell per datum.
    Voronoi,
    Voronoi
);
impl_delaunay_mark!(
    /// Single unified mesh of Voronoi cell boundaries.
    VoronoiMesh,
    VoronoiMesh
);
impl_delaunay_mark!(
    /// Convex hull wrapping each series' points.
    Hull,
    Hull
);
