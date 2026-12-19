# nsh-components

General-purpose native UI components built on [`nsh-base`](https://crates.io/crates/nsh-base)
(`0.10.1`) headless primitives, `nsh-core`, and `nsh-icon` / `nsh-icon-lucide`,
governed by the **NSH Monograph** design system (`docs/design-system/DESIGN.md`).

## Design Principles

- **92-6-2 Achromatic Quiet:** 92% porcelain ivory (`#FAF9F6`) or velvet
  indigo-ink (`#0C0E13`) ground and carbon-ink controls, 6% subtle surface
  stepping and 1px hairlines, and 2% swappable mineral accent (defaulting to
  International Klein Blue `#002FA7`).
- **Complete `nsh/base` Coverage Without Semantic Duplication:** Every `nsh-base`
  interactive, layout, overlay, editor, and rich-content primitive (outside
  `nsh-plot`) is adapted with Monograph tokens and synchronized with
  `nsh_core::element::Tokens` and `nsh_base::set_scrollbar_theme`.
- **Proportional Architectural Radii:** `4 / 6 / 8 / 10 / 14 px` (`Sm / Md / Lg`
  buttons scale proportionally at `4 / 6 / 8 px`; floating menus keep concentric
  `6 px + 4 px = 10 px` nesting).
- **Precision Micro-Craft:** machined 1px top rim + tight contact shadows, soft
  3px focus halos, tabular numerals (`tnum`), stationary fading modal scrims
  with `AnimatedValue` choreography honoring `reduce_motion()`, and WCAG AA
  verified Light/Dark contrast across rest, hover, and pressed states.

## Quick Start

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

Swap the mineral accent globally or inside a subtree:

```rust
set_accent_preset(AccentPreset::Forest);
// or scoped to descendants:
provide_theme(Theme::with_accent(AccentPreset::Vermilion));
```

## Optional Features

All heavy `nsh-base` features (excluding `plot`) are enabled by default and can
be toggled individually via `default-features = false`:

- `editor` — `Editor` and `DiffView`
- `highlight` — syntax highlighting for `Editor`, `DiffView`, and `TextView`
- `rich-editor` — ProseMirror/Tiptap `RichEditor`
- `term` — virtualized `Terminal`
- `emoji-picker` — searchable `EmojiPicker`

## Component Catalog

| Category | Modules & Components |
| --- | --- |
| **Theme & Palette** | `theme` (`Theme`, `ThemeColors`, `ThemeRadii`, `ThemeSpacing`, `ThemeTypography`, `ThemeMotion`, `AccentPreset`, `theme()`, `set_theme()`, `provide_theme()`), `palette` (`ColorScale`, `AccentTokens`, `Oklch`, `Shade`, `Swatch`) |
| **Actions & Toolbars** | `button` (`Button`), `link` (`Link`), `toggle` (`Toggle`, `ToggleGroup`), `toolbar` (`IconButton`, `ToolbarGroup`, `Toolbar`) |
| **Forms & Pickers** | `input` (`TextInput`), `textarea` (`TextArea`), `search_input` (`SearchInput`), `number_input` (`NumberInput`), `otp_input` (`OtpInput`), `select` (`Select`), `combobox` (`Combobox`), `controls` (`Checkbox`, `Switch`, `Tabs`, `Segmented`), `radio` (`RadioGroup`), `slider` (`Slider`), `calendar` (`Calendar`, `DatePicker`), `time_field` (`TimeField`), `color_picker` (`ColorPicker`), `emoji_picker` (`EmojiPicker`), `dropzone` (`FileDropZone`) |
| **Navigation & Chrome** | `navigation` (`Breadcrumb`, `Pagination`, `NavigationStack`, `NavigationPage`), `stepper` (`Stepper`), `shell` (`AppShell`, `SidebarSection`, `SidebarItem`), `title_bar` (`TitleBar`), `scrollbar` (`Scrollbar`) |
| **Surfaces & Layout** | `card` (`Card`, `PigmentPlate`, `Divider`), `resizable` (`ResizablePanelGroup`, `ResizablePanel`), `split_view` (`SplitView`), `dock` (`DockArea`), `disclosure` (`Accordion`, `Collapsible`), `list` (`ListView`, `ListRow`, `PropertyList`), `tree` (`TreeView`, `TreeNode`) |
| **Overlays & Menus** | `overlay` (`ModalDialog`, `Popover`, `Toast`, `ToastStack`, `Tooltip`), `alert_dialog` (`AlertDialog`), `sheet` (`Sheet`), `menu` (`Menu`, `MenuItem`, `MenuButton`, `MenuBar`, `ContextMenu`), `command` (`CommandPalette`), `hover_card` (`HoverCard`) |
| **Data, Editors & Feedback** | `table` (`Table`), `data_table` (`DataTable`), `text_view` (`TextView`), `editor` (`Editor`), `diff_view` (`DiffView`), `rich_editor` (`RichEditor`), `terminal` (`Terminal`), `carousel` (`Carousel`), `stat` (`StatStrip`, `StatItem`), `meter` (`RadialGauge`, `Rating`), `badge` (`StatusDot`, `Badge`), `avatar` (`Avatar`, `AvatarGroup`), `alert` (`Callout`), `feedback` (`Progress`, `Skeleton`, `EmptyState`, `Kbd`), `code_block` (`CodeBlock`, `InlineCode`) |

## Preview & Verification

```bash
# Launch the interactive native documentation gallery
cargo run -p nsh-components --example gallery

# Run WCAG AA contrast unit tests and headless NSH mounting tests
cargo test -p nsh-components
```