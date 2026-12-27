# CaptionUI

Native UI component and data visualization libraries for
[Native Shell (NSH)](https://nsh.dev), written in pure Rust.

## Workspace Layout

| Path | Crate / Artifact | Description |
| --- | --- | --- |
| [`crates/nsh-components`](crates/nsh-components/README.md) | `nsh-components` | General-purpose native UI component library governed by the **NSH Monograph** design system, with a 69-page interactive docs gallery (`gallery`). |
| [`crates/nsh-plot`](crates/nsh-plot/README.md) | `nsh-plot` | Observable Plot–style data visualization library backed by native Canvas 2D drawing, with a 451-example interactive gallery and benchmark harness (`plot-vis`). |
| [`docs/design-system`](docs/design-system/DESIGN.md) | NSH Monograph | Design tokens, 92-6-2 palette specification, radii/motion rules, and Light/Dark HTML specimen sheets. |

## Interactive Examples

Both crates ship a native NSH gallery app as a Cargo example:

```bash
# Launch the nsh-components documentation gallery (69 pages)
cargo run -p nsh-components --example gallery

# Launch the nsh-plot visualization gallery (451 Observable Plot examples)
cargo run -p nsh-plot --example plot-vis
```

## `nsh-components`

General-purpose native UI components built on `nsh-base` headless primitives,
`nsh-core`, and `nsh-icon` / `nsh-icon-lucide`, styled with the **NSH
Monograph** design system (92-6-2 porcelain ivory / velvet indigo-ink grounds,
swappable OKLCH mineral accents, proportional `4 / 6 / 8 / 10 / 14 px` radii,
and WCAG AA verified Light/Dark contrast).

```rust
use nsh_components::prelude::*;
use nsh_core::prelude::*;

#[component]
fn Panel() -> impl IntoElement {
    theme().apply_runtime();
    let query = signal(String::new());
    let enabled = signal(true);

    Card::new()
        .child(SearchInput::new(query).placeholder("Search...").shortcut("⌘K"))
        .child(Switch::new(enabled).label("Sync appearance"))
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .child(Button::new("Cancel").variant(ButtonVariant::Secondary))
                .child(Button::new("Apply").variant(ButtonVariant::Ink)),
        )
}
```

See [`crates/nsh-components/README.md`](crates/nsh-components/README.md) for the
full component catalog, accent presets, and optional Cargo features.

## `nsh-plot`

A Rust-idiomatic Grammar-of-Graphics visualization library backed by native
Canvas 2D drawing: pass native Rust slices and structs (`&[T]`, `Vec<T>`)
directly to scoped layer builders (`Scatter`, `Line`, `Area`, `Bar`, `Histogram`,
`Rule`, `Text`, …) with inferred field closures, typed scales (`Axis`,
`ColorScale`, `Scheme`), and composable transforms (`Bin`, `Group`, `Stack`,
`Window`, `Normalize`, `Select`). Charts render as layered `Plot` /
`RetainedPlot` NSH elements with memoized static Canvas 2D drawings, native
appear motion, and sub-millisecond hover crosshairs and tooltips.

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

See [`crates/nsh-plot/README.md`](crates/nsh-plot/README.md) for the full list
of marks, scales, transforms, faceting, and layered rendering architecture.

## Verification & Benchmarks

```bash
# Type-check all crates, examples, and tests
cargo check --workspace --examples --tests

# Run all unit tests, WCAG contrast checks, regression tests, doctests,
# and headless NSH interaction & mounting sweeps
cargo test --workspace

# Verify all 451 ported Observable Plot examples record valid Canvas drawings
cargo run --release -p nsh-plot --example plot-vis -- snapshots

# Benchmark RetainedPlot hover latency vs full rebuild
BENCH_PAGE=transforms/group cargo run --release -p nsh-plot --example plot-vis -- frame-bench
```
