# RFC: Rust-Idiomatic API for `nsh-plot`

**Status:** Approved for implementation
**Crate:** `crates/nsh-plot`

## Motivation

`nsh-plot` currently mirrors Observable Plot's TypeScript/JavaScript API almost 1-to-1:
- Users must box typed Rust structs into dynamic `Table::empty().with("field", Value::Number(...))` rows and downcast inside callbacks (`|d: &Table| d.num("year")`).
- `ColorChannel::from(&str)` guesses whether a string is a CSS color, CSS variable (`"var(--plot-background)"`), or field name.
- Enums and options rely on strings, sign prefixes, and JS port names (`type_name("log")`, `r#type(...)`, `scheme("BuRd")`, `marker("dot")`, `sort_domain("y", "-x", false)`, `Plot::plot()`).
- `TypedMark<K>` implements all 9 option traits via blanket impls, exposing 120+ unrelated methods on every mark and requiring `use nsh_plot::prelude::*`.
- `Plot` duplicates configuration across `frame_options` vs `scales`, `stack` vs `stack_spec`, and three redundant mark-building styles.
- Transforms are flattened into ~40 mutating flags with order hacks (`window_after_group`, `select_post`).

The underlying engine (`render/`, `scale.rs`, `frame.rs`, `paint.rs`, `transform/`, `retained.rs`) is already well-isolated and verified by 222 unit tests and 451 `plot-vis` examples. This RFC replaces the public API with a clean, strongly-typed, Rust-idiomatic surface and migrates all tests and `plot-vis` examples to it.

---

## Core Design Decisions

1. **Top-level builder**: `Plot<T = ()>`
   - `Plot::new()` for empty multi-dataset plots.
   - `Plot::from(data)` (`Plot<T>`) for data-bound single-dataset plots with typed `on_hover(&T)`, `on_press(&T)`, and `tooltip(&T)` callbacks.
   - No `Plot::plot()` self-named constructor.
2. **Data Model — Typed Rust first + Dynamic opt-in**:
   - `IntoValue` for `f64`, `f32`, integer types, `bool`, `&'static str`, `String`, `SharedString`, `Cow<'_, str>`, `NaiveDate`, `DateTime<Utc>`, `Option<V>`, `Rc<Geometry>`, and `Value`.
   - Layer constructors borrow `&[T]` (or any `AsRef<[T]>`, `Vec<T>`, `Data<T>`, `&Dataset`) with non-`'static` closures so callers can capture local variables and never clone `T`. Channels are materialized into the engine's internal buffers when added via `.layer(...)`, keeping `Plot` `'static` for NSH `IntoElement`.
   - `str_by(|d: &T| d.name.as_str())` handles borrowed `&str` fields with zero cloning when `d.name` is an owned `String`.
   - Opt-in dynamic data (`Dataset` / `Row`, aliasing `Table`): `col("Date")` implements the accessor trait for `Row` and carries `"Date"` as the default axis/tooltip label.
3. **Scoped Mark / Layer Structs (Inherent Methods, No Blanket Trait Soup)**:
   - Orientation via constructors (`Bar::vertical`, `Bar::horizontal`, `Area::vertical`, `Area::horizontal`, `Rule::x`, `Rule::y`, `Rect::new` / `Rect::vertical` / `Rect::horizontal`, `Tick::x`, `Tick::y`, `BoxPlot::vertical` / `BoxPlot::horizontal`, `Violin::vertical` / `Violin::horizontal`, `Density::x` / `Density::y` / `Density::xy`, `Waffle::vertical` / `Waffle::horizontal`, `Difference::vertical` / `Difference::horizontal`, `LinearRegression::x` / `LinearRegression::y`, `Bollinger::x` / `Bollinger::y`).
   - Naming: `Scatter` (instead of `Dot`), `Line`, `Area`, `Bar`, `Rect`, `Cell`, `Rule`, `Tick`, `Text`, `Link`, `Arrow`, `Vector`, `Spike`, `Histogram`, `BoxPlot`, `Violin`, `Density`, `Hexbin`, `Hexgrid`, `Contour`, `Raster`, `LinearRegression`, `Bollinger`, `Difference`, `Pie`, `Arc`, `Waffle`, `Geo`, `Tree`, `Image`, `DelaunayLink`, `DelaunayMesh`, `Voronoi`, `VoronoiMesh`, `Hull`, `Crosshair`, `Tip`, `Frame`, `AxisMark`, `GridMark`.
   - Each layer struct exposes ONLY the inherent methods valid for that mark, plus universal layer methods (`fill`, `fill_by`, `fill_fn`, `stroke`, `stroke_by`, `stroke_fn`, `opacity`, `clip`, `filter`, `facet_x`, `facet_y`, `tip`, `title`, `transform`, `into_plot`).
4. **Unambiguous Visual Channels & Typed Enums**:
   - Constant vs scaled vs per-datum computed channels are distinct methods:
     - `.fill(Color)` / `.fill_by(|d| d.cat)` / `.fill_fn(|d| color)`
     - `.stroke(Color)` / `.stroke_by(|d| d.cat)` / `.stroke_fn(|d| color)`
     - `.radius(f32)` / `.radius_by(|d| d.val)` / `.radius_fn(|d| px)`
     - `.opacity(f32)` / `.opacity_by(|d| d.val)`
     - `.stroke_width(f32)` / `.stroke_width_by(|d| d.val)`
     - `.symbol(Symbol)` / `.symbol_by(|d| d.cat)`
   - `Color` accepts `Hsla`, `Rgba`, `nsh_core::Color`, `Color::hex(0xrrggbb)`, `Color::rgb(r, g, b)`, `Color::Current`, `Color::Background`, and explicit `Color::parse_css(&str)`.
   - Typed enums everywhere: `Scheme`, `Marker`, `Interpolate`, `ImageRendering`, `FontVariant`, `Legend`, `Curve`, `BlendMode`, `Sweep`, `Symbol`, `AxisAnchor`, `LabelAnchor`, `FrameAnchor`, `TextAnchor`, `LineAnchor`, `VectorAnchor`.
5. **Unified Scales & Axes**:
   - Single source of truth in `Scales` (removing redundant `FrameOptions` duplication).
   - Value builders: `Axis::linear()`, `Axis::log()`, `Axis::symlog()`, `Axis::sqrt()`, `Axis::pow(exp)`, `Axis::utc()`, `Axis::band()`, `Axis::point()` accepting Rust ranges (`0.0..=100.0`) or discrete iterators for `.domain(...)`.
   - `ColorScale::sequential(Scheme::Viridis)`, `ColorScale::diverging(Scheme::BuRd)`, `ColorScale::categorical(Scheme::Observable10)`, `ColorScale::linear()`, `ColorScale::threshold()`, `ColorScale::quantize()`, `ColorScale::quantile()`, `ColorScale::cyclical(Scheme::Rainbow)`, `ColorScale::identity()`.
   - `RadiusScale`, `OpacityScale`, `SymbolScale`, `LengthScale`, `FacetAxis`.
6. **Composable, Order-Preserving Transforms**:
   - Structured transform builders: `Bin`, `Group`, `Stack`, `Window`, `Normalize`, `Select`, `Dodge`, `Shift`, `Map`, `SortDomain`, `Shuffle`.
   - Typed channel output methods (`.x(Reduce::Median)`, `.y(Reduce::Count)`, `.fill(Reduce::Mean)`) instead of string channel names.
   - Explicit ordering eliminates `window_after_group` and `select_post`.

---

## Phased Rollout

### Phase 1: Internal Engine Cleanup (Zero Behavioral Regressions)
- Audit and unify `FrameOptions` into `Scales` so `Plot` has one scale authority.
- Add typed enums (`Scheme`, `FontVariant`, `Color`, `Edges`, `Legend`, etc.) usable across the crate.

### Phase 2: Rust-Idiomatic Public API (`api/` → crate root)
- Implement `IntoValue`, `Accessor<T>`, `str_by`, `col()`, `Data<T>`, `Row`.
- Implement `Axis`, `ColorScale`, `NumericScale`, `SymbolScale`, `Legend`, `Edges`.
- Implement typed transform builders (`Bin`, `Group`, `Stack`, `Window`, `Normalize`, `Select`, `Dodge`, `Shift`, `Map`, `SortDomain`, `Reduce`).
- Implement scoped layer structs (`Scatter`, `Line`, `Area`, `Bar`, `Rect`, `Cell`, `Rule`, `Tick`, `Text`, `Histogram`, `BoxPlot`, `Violin`, `Density`, `Hexbin`, `Hexgrid`, `Contour`, `Raster`, `LinearRegression`, `Bollinger`, `Difference`, `Pie`, `Arc`, `Waffle`, `Link`, `Arrow`, `Vector`, `Spike`, `Geo`, `Tree`, `Image`, `Delaunay*`, `Voronoi*`, `Hull`, `Crosshair`, `Tip`, `Frame`, `AxisMark`, `GridMark`).
- Implement `Plot<T = ()>` (both `.layer(...)` and `Plot::from(data)` shorthand + typed `on_hover`/`on_press`/`tooltip`).

### Phase 3: Full Migration & Legacy Removal
- Migrate all 451 `examples/plot-vis` examples to the new Rust-idiomatic API and verify with `plot-vis -- snapshots`.
- Migrate all library unit tests and doctests.
- Remove legacy JS-port API surface (`marks.rs` free functions, blanket `MarkOptions` traits, `Plot::plot()`, `type_name`, stringly-typed `ColorChannel::from(&str)` guesswork) and update `README.md`.
