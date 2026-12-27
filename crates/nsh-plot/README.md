# nsh-plot

A Rust-idiomatic Grammar-of-Graphics data visualization library for
[Native Shell (NSH)](https://nsh.dev), backed by native Canvas 2D drawing and a
high-performance retained hover/tooltip layer.

Pass typed Rust structs and slices directly to scoped layer builders
(`Scatter`, `Line`, `Area`, `Bar`, `Histogram`, `Rule`, `Text`, …) with
inferred closures, strongly-typed scales (`Axis`, `ColorScale`, `Scheme`), and
composable transforms (`Bin`, `Group`, `Stack`, `Window`, `Normalize`,
`Select`). Opt-in dynamic `Dataset` / `Row` support is included for runtime
CSV/JSON data.

## Quick Start

```rust
use nsh_core::prelude::*;
use nsh_plot::prelude::*;

struct Sale {
    region: &'static str,
    sales: f64,
}

let data = vec![
    Sale { region: "North", sales: 158.0 },
    Sale { region: "South", sales: 42.0 },
];

let plot = Plot::from(data)
    .title("Sales by region")
    .y_axis(Axis::linear().zero(true).grid(true))
    .with_layer(|rows| {
        Bar::vertical(rows, |d| d.region, |d| d.sales)
            .fill(Color::steel_blue())
            .corner_radius(4.0)
    })
    .rule_y(0.0)
    .retained();

view().h(px(440.)).child(plot)
```

## Interactive Gallery (`plot-vis`)

`examples/plot-vis` is a native NSH gallery of 451 ported Observable Plot
documentation examples, plus built-in verification and benchmark subcommands:

```bash
# Launch the interactive native gallery window
cargo run -p nsh-plot --example plot-vis

# Verify all 451 ported Observable Plot examples record valid Canvas drawings
cargo run --release -p nsh-plot --example plot-vis -- snapshots

# Benchmark hover latency vs full rebuild
BENCH_PAGE=transforms/group cargo run --release -p nsh-plot --example plot-vis -- frame-bench

# List all available subcommands (snapshots, frame-bench, bench, dump, hover-capture, compare)
cargo run -p nsh-plot --example plot-vis -- --help
```

## Performance & Interaction Architecture

`nsh-plot` splits every chart into three dedicated NSH layers so pointer
tracking stays sub-millisecond even on pages with dozens of charts:

1. **Memoized Static Canvas (`RetainedPlot`)**: resolves the transform pipeline,
   scales, layout and marks once per `(size, theme, scale_factor)` and records a
   single native Canvas 2D `Drawing` (replayed natively via Core Graphics on
   macOS/iOS, Direct2D on Windows, Cairo on Linux, Android Canvas, or Web
   Canvas). Moving the pointer never re-runs transforms or re-records static
   geometry.
2. **Native Appear Motion**: driven by an `AnimatedValue` clip reveal on the
   platform animator (zero Rust work per animation frame, automatically
   disabled under `reduce_motion()`).
3. **Interactive Hover & Keyboard Layer**:
   - Lightweight overlay `Canvas` with native `AnimatedValue` fade drawing the
     crosshair (vertical/horizontal/both with band tint), interval-mark
     highlight frame, and per-series haloed dots.
   - Native NSH tooltip view (built-in themed card, custom `Plot::tooltip`
     formatter, or one app element from `Plot::tooltip_content` that the app
     fills from `Plot::on_hover`), automatically flipped to stay inside the
     chart bounds.
   - Keyboard accessibility: focusable charts support `←` / `→` to step across
     data points and `Escape` to clear hover; text marks label the data and
     are not stepped to.
   - Presses: `Plot::on_press` hears the datum a mouse button is released
     over, or the keys' hovered one on Return or Space.

## Features

- **Marks**: `dot`, `dotX`/`dotY`, `line`, `lineX`/`lineY`, `areaY`/`areaX`,
  `barY`/`barX`, `rect`, `rectX`/`rectY`, `cell`, `ruleX`/`ruleY`,
  `tickX`/`tickY`, `text`, `tip`, `vector`, `spike`, `arrow`, `link`,
  `boxX`/`boxY`, `violinX`/`violinY`, `densityX`/`densityY`, `density`,
  `hexbin`, `hexgrid`, `contour`, `raster`, `pie`, `arc`, `waffle`,
  `linearRegressionX`/`Y`, `bollingerX`/`Y`, `differenceX`/`Y`, `tree`, `geo`,
  `image`, `delaunayLink`, `delaunayMesh`, `hull`, `voronoi`, `voronoiMesh`,
  `axisX`/`axisY`, `gridX`/`gridY`, `frame`, and `Plot::auto`.
- **Scales**: linear, log, pow, sqrt, symlog; continuous, band, point and
  ordinal scales with `nice`, `clamp`, `reverse`, `zero`, `inset`, `padding`,
  calendar date ticks, and Observable10 / sequential / diverging color ranges.
- **Transforms**: `group`/`groupX`/`groupY`/`groupZ`, `bin`/`binX`/`binY`,
  `stack`, `window`, `dodgeX`/`dodgeY`, `normalize`, `select`, `map`, `shift`,
  `shuffle`, `sort`, `reverse`, `filter`, `interval`, and `centroid`.
- **Faceting & Theming**: `fx`/`fy` small multiples sharing one scale;
  `PlotTheme` reactively projects `nsh_base::Theme` for both Light and Dark
  appearances.

## Verification

```bash
# Run unit tests, regression tests, parity tests, doctests, and plot-vis interaction sweeps
cargo test -p nsh-plot
```
