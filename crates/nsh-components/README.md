# nsh-components

General-purpose native UI components built on [`nsh-base`](https://crates.io/crates/nsh-base)
headless primitives (`default-features = false`), `nsh-core`, and `nsh-icon` /
`nsh-icon-lucide`, governed by the **NSH Monograph** design system
(`docs/design-system/DESIGN.md`).

## Design Principles

- **92-6-2 Achromatic Quiet:** 92% porcelain ivory (`#FAF9F6`) or velvet
  indigo-ink (`#0C0E13`) ground and carbon-ink controls, 6% subtle surface
  stepping and 1px hairlines, and 2% swappable mineral accent (defaulting to
  International Klein Blue `#002FA7`).
- **Headless WAI-ARIA Foundation:** Accessibility roles/states, keyboard roving
  focus, typeahead, popup positioning, modal focus locks, and native spring
  indicator/disclosure physics are delegated to `nsh-base` while keeping heavy
  optional features (`editor`, `plot`, `rich-editor`, `term`) disabled.
- **Proportional Architectural Radii:** `4 / 6 / 8 / 10 / 14 px` (`Sm / Md / Lg`
  buttons scale proportionally at `4 / 6 / 8 px`; floating menus keep concentric
  `6 px + 4 px = 10 px` nesting).
- **Precision Micro-Craft:** machined 1px top rim + tight contact shadows, soft
  3px focus halos, tabular numerals (`tnum`), stationary fading modal scrims
  with `AnimatedValue` choreography honoring `reduce_motion()`, and WCAG AA
  verified Light/Dark contrast across all accent presets.

## Quick Start

```rust
use nsh_components::prelude::*;
use nsh_core::prelude::*;

#[component]
fn Panel() -> impl IntoElement {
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

Swap the mineral accent globally or inside a subtree:

```rust
set_accent_preset(AccentPreset::Forest);
// or scoped to descendants:
provide_theme(Theme::with_accent(AccentPreset::Vermilion));
```

## Component Catalog (36 Modules, 50 Components)

| Category | Modules & Components |
| --- | --- |
| **Theme & Tokens** | `theme` (`Theme`, `ThemeColors`, `ThemeRadii`, `ThemeSpacing`, `ThemeTypography`, `ThemeMotion`, `AccentPreset`, `theme()`, `set_theme()`, `provide_theme()`) |
| **Actions & Toolbars** | `button` (`Button`), `toolbar` (`IconButton`, `ButtonGroup`, `Toolbar`) |
| **Forms & Inputs** | `input` (`TextInput`), `textarea` (`TextArea`), `search_input` (`SearchInput`), `number_input` (`NumberInput`), `otp_input` (`OtpInput`), `select` (`Select`), `controls` (`Checkbox`, `Switch`, `Tabs`, `Segmented`), `radio` (`RadioGroup`), `slider` (`Slider`), `calendar` (`Calendar`, `DatePicker`), `dropzone` (`FileDropZone`) |
| **Surfaces & Layout** | `shell` (`AppShell`, `SidebarSection`, `SidebarItem`), `card` (`Card`, `PigmentPlate`, `Divider`), `split_pane` (`SplitPane`), `disclosure` (`Accordion`), `list` (`ListView`, `ListRow`, `PropertyList`), `tree` (`TreeView`, `TreeNode`) |
| **Overlays & Menus** | `overlay` (`ModalDialog`, `PopoverMenu`, `MenuItem`, `Toast`, `Tooltip`), `drawer` (`Drawer`), `command` (`CommandPalette`), `context_menu` (`ContextMenu`), `hover_card` (`HoverCard`) |
| **Data & Feedback** | `table` (`Table`), `stat` (`StatStrip`, `StatItem`), `meter` (`RadialGauge`, `Rating`), `badge` (`StatusDot`, `Badge`), `chip` (`Chip`), `avatar` (`Avatar`), `alert` (`Callout`), `feedback` (`Progress`, `Skeleton`, `EmptyState`, `Kbd`), `navigation` (`Breadcrumb`, `Pagination`), `stepper` (`Stepper`), `code_block` (`CodeBlock`, `InlineCode`) |

## Preview & Verification

```bash
# Launch the interactive 50-page native documentation gallery
cargo run -p nsh-components --example gallery

# Run WCAG AA contrast unit tests and headless NSH mounting tests
cargo test -p nsh-components
```