---
version: alpha
name: NSH Monograph
description: Restrained, high-craft UI design system for nsh-components on nsh-core. Built on achromatic porcelain-ivory and deep ink grounds, tight architectural proportions, hairline physical rims, and a swappable mineral accent (defaulting to International Klein Blue).
---

# NSH Monograph

## Overview

NSH Monograph is the visual language for `nsh-components`, a general-purpose native UI component library built on `nsh-core` alongside `nsh-plot`. Its aesthetic anchor is **quiet, architectural precision** (a contemporary museum monograph meeting a precision optical instrument): expansive calm surfaces free of decorative noise, paired with tactile micro-craft on the controls you actually touch.

Three principles govern every decision:

- **Achromatic quiet first (92-6-2):** roughly 92% of any view is pure neutral ground and ink (`#FAF9F6` porcelain ivory in light mode, `#0C0E13` velvet ink in dark mode), 6% is subtle surface stepping and hairline dividers, and only 2% carries color. Everyday controls (navigation rows, secondary buttons, checkboxes, toggles, table selection) stay monochrome ink and ivory so the interface never degrades into generic enterprise chrome.
- **Swappable mineral accent:** the system defaults to **International Klein Blue** (`#002FA7`), paired with restrained Vermilion (`#B93224`) and Matte Gold (`#C9A55A`) seal roles. Because the visual authority comes from proportion, surface contrast, and edge craft rather than color volume, any application can swap `{colors.primary}` to another deep mineral pigment without losing cohesion.
- **No large-area ornateness; precision lives in micro-details:** no radial blobs, no frosted glass blur, no card-inside-card nesting, and no rainbow badge clusters. Craft is felt through crisp `6px / 10px` proportions, physical hairline-plus-rim edges, calibrated slider ticks, soft precision focus halos, tabular numerals, and generous whitespace.

Light mode (Porcelain Ivory) and dark mode (Velvet Ink) share identical semantic roles mapped directly to `nsh_core::AdaptiveColor`.

## Colors

Color is treated as a scarce material. Light mode uses luminous, chalk-clean **Porcelain Ivory** (`#FAF9F6`) rather than yellow-tinted sepia paper, keeping neutral ink (`#141518`) crisp and letting deep pigment accents read with clarity. Dark mode uses calm **Velvet Indigo-Ink** (`#0C0E13`) stepped by subtle luminance lifts (`#13161F`, `#1A1E2A`), never stark `#000000` and never glaring white cards dropped onto dark chrome.

- **Achromatic control spine (`{colors.light.ink-action}` `#141518` / `{colors.dark.ink-action}` `#F0EFEA`):** everyday primary actions, switches, checkboxes, and slider tracks use monochrome ink so multiple controls can coexist calmly without visual noise.
- **Primary accent (`{colors.primary}` `#002FA7`, dark `{colors.dark.primary}` `#2351D4`):** reserved strictly for the single decisive focal action per screen, a rare reversed solid pigment plate, a 5px active indicator dot, or a chart's focal highlight. Warm ivory text (`#FAF9F6`) achieves 10.15:1 contrast in light mode and 6.23:1 in dark mode; dark-mode text/icon accents use `{colors.dark.primary-text}` (`#7AA0FF`, 7.63:1).
- **Editorial seals (`{colors.vermilion}` `#B93224`, `{colors.gold-fill}` `#C9A55A`):** used sparingly as single-point status dots, pinned indicators, or confirmed destructive actions. Never cluster blue, red, gold, and green badges inside the same small card.
- **Dedicated semantic roles (`{colors.success}`, `{colors.warning}`, `{colors.error}`):** separated from editorial seals so form validation and system status never borrow brand accents. Every text-on-fill pair passes WCAG AA (at least 4.5:1).

```yaml
colors:
  primary: "#002FA7"
  on-primary: "#FAF9F6"
  primary-hover: "#002485"
  primary-pressed: "#001B66"
  vermilion: "#B93224"
  on-vermilion: "#FAF9F6"
  vermilion-hover: "#9E281B"
  gold: "#7A5A17"
  gold-fill: "#C9A55A"
  on-gold-fill: "#141518"
  success: "#1E6B47"
  on-success: "#FAF9F6"
  warning: "#8A540E"
  on-warning: "#FAF9F6"
  error: "#A82424"
  on-error: "#FAF9F6"
  light:
    surface: "#FAF9F6"
    surface-raised: "#FFFFFF"
    surface-sunken: "#F2F1ED"
    surface-hover: "#EAE9E4"
    ink-action: "#141518"
    ink-action-hover: "#26282E"
    on-ink-action: "#FAF9F6"
    on-surface: "#141518"
    on-surface-secondary: "#555862"
    on-surface-muted: "#696D78"
    border: "#E5E4DF"
    border-control: "#CFCED0"
    border-subtle: "#EFEFE9"
    focus-ring: "#002FA7"
  dark:
    surface: "#0C0E13"
    surface-raised: "#13161F"
    surface-sunken: "#080A0E"
    surface-hover: "#1A1E2A"
    ink-action: "#F0EFEA"
    ink-action-hover: "#E2E0D8"
    on-ink-action: "#0C0E13"
    primary: "#2351D4"
    primary-hover: "#1C43B5"
    primary-text: "#7AA0FF"
    on-primary: "#FAF9F6"
    vermilion: "#E56652"
    on-vermilion: "#0C0E13"
    gold: "#D8B970"
    on-gold: "#0C0E13"
    on-surface: "#F0EFEA"
    on-surface-secondary: "#A7ACB9"
    on-surface-muted: "#8A90A0"
    border: "#222634"
    border-control: "#343A4D"
    border-subtle: "#171A24"
    focus-ring: "#7AA0FF"
```

## Typography

Typography relies on **disciplined scale and weight contrast within one unified grotesque voice** rather than mixing ornate display serifs into desktop application chrome.

- **Primary UI and editorial sans (`Switzer`):** clean Swiss-proportioned grotesque falling back cleanly to `-apple-system, "SF Pro Text", "PingFang SC", "Noto Sans SC", sans-serif`. Headings establish authority through calm medium weight (`500`) and generous whitespace instead of heavy bolding or decorative serif contrast.
- **Technical numerals and quiet labels (`JetBrains Mono`):** paired with `fontFeature: '"tnum"'` for metrics, timestamps, shortcut keycaps, `nsh-plot` readouts, and understated uppercase section metadata (`10px` to `11px` with wide tracking).

**CJK and tracking rules:** negative letter spacing (`-0.024em` on `display`, `-0.018em` on `headline-lg`) applies to Latin runs only; Chinese headings stay at `0em` tracking so glyphs never crowd. Multi-line Chinese passages use `body-cjk` at `1.7` line height. Metrics and labels never tail-truncate.

```yaml
typography:
  display:
    fontFamily: '"Switzer", -apple-system, "SF Pro Display", "PingFang SC", "Noto Sans SC", sans-serif'
    fontSize: 36px
    fontWeight: 500
    lineHeight: 1.15
    letterSpacing: -0.024em
  headline-lg:
    fontFamily: '"Switzer", -apple-system, "SF Pro Display", "PingFang SC", "Noto Sans SC", sans-serif'
    fontSize: 24px
    fontWeight: 500
    lineHeight: 1.25
    letterSpacing: -0.018em
  headline-md:
    fontFamily: '"Switzer", -apple-system, "SF Pro Text", "PingFang SC", "Noto Sans SC", sans-serif'
    fontSize: 18px
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: -0.012em
  title:
    fontFamily: '"Switzer", -apple-system, "SF Pro Text", "PingFang SC", "Noto Sans SC", sans-serif'
    fontSize: 15px
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: 0em
  body-md:
    fontFamily: '"Switzer", -apple-system, "SF Pro Text", "PingFang SC", "Noto Sans SC", sans-serif'
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.6
    letterSpacing: 0em
  body-cjk:
    fontFamily: '"Switzer", -apple-system, "SF Pro Text", "PingFang SC", "Noto Sans SC", sans-serif'
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.7
    letterSpacing: 0em
  body-sm:
    fontFamily: '"Switzer", -apple-system, "SF Pro Text", "PingFang SC", "Noto Sans SC", sans-serif'
    fontSize: 13px
    fontWeight: 400
    lineHeight: 1.55
    letterSpacing: 0em
  label-md:
    fontFamily: '"Switzer", -apple-system, "SF Pro Text", "PingFang SC", "Noto Sans SC", sans-serif'
    fontSize: 13px
    fontWeight: 500
    lineHeight: 1.2
    letterSpacing: 0em
  label-sm:
    fontFamily: '"Switzer", -apple-system, "SF Pro Text", "PingFang SC", "Noto Sans SC", sans-serif'
    fontSize: 12px
    fontWeight: 500
    lineHeight: 1.25
    letterSpacing: 0em
  label-meta:
    fontFamily: '"JetBrains Mono", "SF Mono", ui-monospace, Menlo, monospace'
    fontSize: 11px
    fontWeight: 500
    lineHeight: 1.2
    letterSpacing: 0.1em
    fontFeature: '"tnum"'
  metric-tabular:
    fontFamily: '"JetBrains Mono", "SF Mono", ui-monospace, Menlo, monospace'
    fontSize: 13px
    fontWeight: 500
    lineHeight: 1.3
    letterSpacing: 0em
    fontFeature: '"tnum"'
```

## Layout

Layout runs on a clean 8px spatial rhythm with a 4px micro-step. Open negative space is the primary luxury signal: prefer **cardless open sections separated by 32px to 48px of whitespace and a single 1px hairline** over wrapping every widget group in bordered boxes.

- **Reading measure:** prose caps at `{spacing.measure}` (`40rem`, roughly 65 Latin characters) for effortless scanning.
- **Hit targets:** every interactive control maintains at least `40px` of hit area (visible desktop control height `34px` to `38px`, with invisible hit expansion when compact toolbars require tighter chrome). Hit areas never overlap.
- **Desktop App Shell:** sidebar sits on `{colors.light.surface-sunken}` (`#F2F1ED`) or `{colors.dark.surface-sunken}` (`#080A0E`) at `{spacing.sidebar-width}` (`228px`), separated from the open workspace canvas by one 1px vertical hairline.
- **Tables and charts:** minimum `16px` column gutters, left-aligned text, right-aligned tabular numerals, and subtle horizontal row hairlines without vertical cell grids.

```yaml
spacing:
  unit: 8px
  2xs: 4px
  xs: 8px
  sm: 12px
  md: 16px
  lg: 24px
  xl: 32px
  2xl: 48px
  3xl: 64px
  measure: 40rem
  hit-min: 40px
  sidebar-width: 228px
  sm-bp:
    gutter: 16px
    margin: 16px
    columns: 4
  lg-bp:
    gutter: 24px
    margin: 32px
    columns: 12
```

## Elevation & Depth

Surfaces separate through **precision edge craft (hairline + subtle physical top rim + tight contact shadow)** rather than diffuse ambient shadows or frosted glass.

- **Light mode surface ladder:** sunken tray (`#F2F1ED`) -> porcelain canvas (`#FAF9F6`) -> pure focal surface (`#FFFFFF`). Elevated cards and controls combine a crisp `1px solid rgba(20, 21, 24, 0.09)` outer edge (`#E5E4DF` solid equivalent), a delicate `inset 0 1px 0 rgba(255, 255, 255, 0.9)` top highlight, and a whisper-tight contact shadow `0 1px 2px rgba(20, 21, 24, 0.05)`.
- **Dark mode surface ladder:** sunken tray (`#080A0E`) -> velvet canvas (`#0C0E13`) -> raised card (`#13161F`) -> hover/overlay surface (`#1A1E2A`). Raised layers take a crisp `1px solid rgba(240, 239, 234, 0.08)` border (`#222634` solid equivalent) plus a subtle `inset 0 1px 0 rgba(240, 239, 234, 0.06)` machined top rim.
- **Floating surfaces only (popovers, menus, dialogs, tooltips):**
  - Light floating popover/menu: `0 8px 24px rgba(20, 21, 24, 0.08), 0 1px 2px rgba(20, 21, 24, 0.05)` plus `1px solid #E5E4DF`.
  - Light modal dialog: `0 20px 48px rgba(20, 21, 24, 0.14), 0 2px 6px rgba(20, 21, 24, 0.06)` over a `rgba(20, 21, 24, 0.28)` scrim.
  - Dark floating popover/dialog: `0 16px 40px rgba(0, 0, 0, 0.62)` with a slightly brighter `1px solid #2D3345` rim and `inset 0 1px 0 rgba(240, 239, 234, 0.08)` top edge.
- **No glassmorphism:** translucent blur weakens hairline precision and is omitted.

## Shapes

Shapes adopt a **tight, sculptural radius scale** that feels machined and calm rather than puffy:

- `{rounded.xs}` (`4px`): compact tags, keyboard keycaps, checkboxes, small badges, segmented thumbs, and compact small buttons (`28px` height).
- `{rounded.sm}` (`6px`): standard interactive controls (`34px` default buttons, `36px` text inputs, menu items, segmented trays, tooltips).
- `{rounded.md}` (`8px`): large buttons (`40px` height) and medium nested control groups. Button corner radius scales proportionally with button height (`4px / 6px / 8px` for `Sm / Md / Lg`), never mixing rectangular and full-pill buttons in the same row.
- `{rounded.lg}` (`10px`): cards (used only when containment clarifies grouping), popovers, dropdown menus, dialogs, and data tables.
- `{rounded.xl}` (`14px`): full desktop window frames and rare solid pigment plates.
- `{rounded.full}` (`9999px`): switches, radio buttons, slider thumbs, avatars, and 5px single-point pigment indicators.

**Concentric nesting:** nested rounded surfaces keep concentric math up to `24px` padding (a `6px` menu item inside `4px` of tray padding sits cleanly inside a `10px` popover menu). Thick left accent stripes (> 1px) are banned; indicate selection with clean surface contrast plus a single 5px pigment dot.

```yaml
rounded:
  none: 0px
  xs: 4px
  sm: 6px
  md: 8px
  lg: 10px
  xl: 14px
  full: 9999px
```

## Motion & Micro-interaction

Motion is **frequency-governed and physically quiet**, engineered for `nsh-core` `AnimatedValue`:

- **High-frequency keyboard interactions (0ms):** shortcut triggers, command palette open, focus transitions, and hotkey tab switching are instant.
- **Tactile state feedback (`{motion.state-change}`, `110ms`):** press depression, switch thumb travel, and hover transitions land crisply without overshoot.
- **Popovers and tooltips (`{motion.popover-enter}`, `150ms`):** emerge from `opacity: 0` and `scale(0.97)` anchored to their trigger, never from `scale(0)`.
- **Modals and sheets (`{motion.surface-enter}`, `220ms` / `{motion.surface-exit}`, `140ms`):** exponential deceleration entering (`cubic-bezier(0.16, 1, 0.3, 1)`), brief gentle acceleration leaving (`cubic-bezier(0.3, 0, 1, 1)`). Zero decorative bounce.
- **Properties & reduced motion:** animate `transform` and `opacity` only, never layout dimensions. Under `reduce_motion()` / `prefers-reduced-motion`, replace movement with immediate state updates or `90ms` opacity crossfades while keeping every visual state indicator intact.

```yaml
motion:
  state-change:
    duration: 110ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  popover-enter:
    duration: 150ms
    delay: 0ms
    timingFunction: cubic-bezier(0.16, 1, 0.3, 1)
  surface-enter:
    duration: 220ms
    delay: 0ms
    timingFunction: cubic-bezier(0.16, 1, 0.3, 1)
  surface-exit:
    duration: 140ms
    delay: 0ms
    timingFunction: cubic-bezier(0.3, 0, 1, 1)
```

## Voice & Content Strategy

- **Tone of voice:** Quiet, exact, unhurried. No exclamation marks, no hype vocabulary, no playful filler ("Oops").
- **Capitalization:** Sentence case everywhere (headings, buttons, tabs, menus, labels). Uppercase appears only on short `label-meta` section headers and shortcut labels.
- **Actions:** Verb phrases describing the concrete outcome ("Export snapshot", "Create preset", "Delete layer"), never vague "OK" or "Submit".
- **States:** Distinguish loading ("Rendering 12 charts") from empty ("No presets yet"). Error copy names the cause and the exact next action ("Hex value must be 6 digits, such as #002FA7.").
- **Data & numbers:** Tabular numerals (`tnum`), `YYYY-MM-DD` dates, space before units (`0.18 ms`, `6 px`).

## Components

Every interactive component specifies explicit `default`, `hover`, `pressed`, `focus`, and `disabled` states. **Precision focus treatment:** keyboard focus is always clearly visible via a `1px` accent border (`#002FA7` light / `#7AA0FF` dark) paired with a soft `3px` halo (`rgba(0, 47, 167, 0.16)` light / `rgba(122, 160, 255, 0.24)` dark), keeping keyboard navigation unmistakable without heavy double wireframe outlines.

- **Buttons (`28px / 34px / 40px` heights -> `4px / 6px / 8px` proportional radii):**
  - `button-ink`: the everyday quiet primary control (`#141518` fill with `#FAF9F6` text in light; `#F0EFEA` fill with `#0C0E13` text in dark) with a subtle machined top rim.
  - `button-accent`: the rare focal CTA in `{colors.primary}` (`#002FA7` / dark `#2351D4`), used at most once per primary view.
  - `button-secondary`: pure white `#FFFFFF` (dark `#13161F`) with `1px` crisp hairline border and `0 1px 2px` contact shadow.
  - `button-vermilion`: confirmed destructive action (`#B93224` / dark `#E56652`).
- **Inputs & Precision Controls:** `36px` height, `6px` radius, crisp `1px` border (`#CFCED0` light / `#343A4D` dark) with subtle inset top shadow. Sliders use hairline tracks with calibrated ruler ticks and a clean monochrome machined circular thumb. Switches and checkboxes use carbon ink (light) / warm ivory (dark), keeping everyday forms serene.
- **Navigation, Tables & Overlays:** active sidebar items use a calm tonal step (`#EAE9E4` light / `#1A1E2A` dark, never a jarring pure-white sticker on a stone sidebar) paired with deep ink text and a single 5px pigment indicator dot (never a colored wash stripe). Popovers and dialogs use `10px` radius with concentric `6px` inner items (`4px` tray padding).
- **Quiet Pigment Plate (`plate-accent`):** `14px` radius, clean solid `{colors.primary}` surface with subtle inner top hairline and warm ivory reversed typography, reserved for rare focal hero blocks or intentional empty states without loud decorative graphics.

Canonical specimen sheets (Light Porcelain Ivory and Dark Velvet Ink):

- **Core Controls & Craft Specimen** -> `@components/overview.html`: `button-ink`, `button-ink-hover`, `button-accent`, `button-accent-hover`, `button-accent-pressed`, `button-secondary`, `button-secondary-hover`, `button-vermilion`, `button-vermilion-hover`, `button-disabled`, `badge-neutral`, `badge-success`, `badge-warning`, `badge-gold-solid`, `input-default`, `input-error`, `input-disabled`, `card-monograph`, `plate-accent`, `tooltip-default`, `button-ink-dark`, `button-accent-dark`, `button-accent-dark-hover`, `button-secondary-dark`, `button-vermilion-dark`, `button-gold-dark`, `input-dark`, `card-monograph-dark`, `plate-accent-dark`
- **Desktop App Shell & Data Table Sheet** -> `@components/app-shell.html`: `sidebar-shell`, `sidebar-shell-dark`, `nav-item-active`, `nav-item-hover`, `nav-item-active-dark`, `segmented-active`, `table-monograph`, `table-monograph-dark`
- **Overlays, Menus & Empty States Sheet** -> `@components/overlays.html`: `dialog-monograph`, `dialog-monograph-dark`, `popover-menu`, `popover-menu-dark`, `toast-monograph`, `toast-monograph-dark`, `empty-state-ivory`, `empty-state-accent`

```yaml
components:
  button-ink:
    backgroundColor: "{colors.light.ink-action}"
    textColor: "{colors.light.on-ink-action}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-ink-hover:
    backgroundColor: "{colors.light.ink-action-hover}"
    textColor: "{colors.light.on-ink-action}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-ink-sm:
    backgroundColor: "{colors.light.ink-action}"
    textColor: "{colors.light.on-ink-action}"
    typography: "{typography.label-sm}"
    rounded: "{rounded.xs}"
    padding: 10px
    height: 28px
  button-ink-lg:
    backgroundColor: "{colors.light.ink-action}"
    textColor: "{colors.light.on-ink-action}"
    typography: "{typography.body-md}"
    rounded: "{rounded.md}"
    padding: 18px
    height: 40px
  button-accent:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-accent-hover:
    backgroundColor: "{colors.primary-hover}"
    textColor: "{colors.on-primary}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-accent-pressed:
    backgroundColor: "{colors.primary-pressed}"
    textColor: "{colors.on-primary}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-secondary:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-secondary-hover:
    backgroundColor: "{colors.light.surface-hover}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-vermilion:
    backgroundColor: "{colors.vermilion}"
    textColor: "{colors.on-vermilion}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-vermilion-hover:
    backgroundColor: "{colors.vermilion-hover}"
    textColor: "{colors.on-vermilion}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-disabled:
    backgroundColor: "{colors.light.surface-sunken}"
    textColor: "{colors.light.on-surface-muted}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  badge-neutral:
    backgroundColor: "{colors.light.surface-sunken}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-meta}"
    rounded: "{rounded.xs}"
    padding: 6px
  badge-success:
    backgroundColor: "{colors.success}"
    textColor: "{colors.on-success}"
    typography: "{typography.label-meta}"
    rounded: "{rounded.xs}"
    padding: 6px
  badge-warning:
    backgroundColor: "{colors.warning}"
    textColor: "{colors.on-warning}"
    typography: "{typography.label-meta}"
    rounded: "{rounded.xs}"
    padding: 6px
  badge-gold-solid:
    backgroundColor: "{colors.gold-fill}"
    textColor: "{colors.on-gold-fill}"
    typography: "{typography.label-meta}"
    rounded: "{rounded.xs}"
    padding: 6px
  input-default:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: 12px
    height: 36px
  input-error:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.error}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: 12px
    height: 36px
  input-disabled:
    backgroundColor: "{colors.light.surface-sunken}"
    textColor: "{colors.light.on-surface-muted}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: 12px
    height: 36px
  card-monograph:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.lg}"
    padding: 24px
  plate-accent:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.body-md}"
    rounded: "{rounded.xl}"
    padding: 28px
  tooltip-default:
    backgroundColor: "{colors.light.on-surface}"
    textColor: "{colors.on-primary}"
    typography: "{typography.label-sm}"
    rounded: "{rounded.sm}"
    padding: 8px
  button-ink-dark:
    backgroundColor: "{colors.dark.ink-action}"
    textColor: "{colors.dark.on-ink-action}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-accent-dark:
    backgroundColor: "{colors.dark.primary}"
    textColor: "{colors.dark.on-primary}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-accent-dark-hover:
    backgroundColor: "{colors.dark.primary-hover}"
    textColor: "{colors.dark.on-primary}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-secondary-dark:
    backgroundColor: "{colors.dark.surface-raised}"
    textColor: "{colors.dark.on-surface}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-vermilion-dark:
    backgroundColor: "{colors.dark.vermilion}"
    textColor: "{colors.dark.on-vermilion}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  button-gold-dark:
    backgroundColor: "{colors.dark.gold}"
    textColor: "{colors.dark.on-gold}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 14px
    height: 34px
  input-dark:
    backgroundColor: "{colors.dark.surface-sunken}"
    textColor: "{colors.dark.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: 12px
    height: 36px
  card-monograph-dark:
    backgroundColor: "{colors.dark.surface-raised}"
    textColor: "{colors.dark.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.lg}"
    padding: 24px
  plate-accent-dark:
    backgroundColor: "{colors.dark.primary}"
    textColor: "{colors.dark.on-primary}"
    typography: "{typography.body-md}"
    rounded: "{rounded.xl}"
    padding: 28px
  sidebar-shell:
    backgroundColor: "{colors.light.surface}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.xl}"
  sidebar-shell-dark:
    backgroundColor: "{colors.dark.surface}"
    textColor: "{colors.dark.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.xl}"
  nav-item-active:
    backgroundColor: "{colors.light.surface-hover}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    height: 34px
  nav-item-hover:
    backgroundColor: "{colors.light.surface-hover}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    height: 34px
  nav-item-active-dark:
    backgroundColor: "{colors.dark.surface-hover}"
    textColor: "{colors.dark.on-surface}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    height: 34px
  segmented-active:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-sm}"
    rounded: "{rounded.xs}"
    padding: 6px
  table-monograph:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.lg}"
    padding: 16px
  table-monograph-dark:
    backgroundColor: "{colors.dark.surface-raised}"
    textColor: "{colors.dark.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.lg}"
    padding: 16px
  dialog-monograph:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.lg}"
    padding: 24px
  dialog-monograph-dark:
    backgroundColor: "{colors.dark.surface-raised}"
    textColor: "{colors.dark.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.lg}"
    padding: 24px
  popover-menu:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.lg}"
    padding: 4px
  popover-menu-dark:
    backgroundColor: "{colors.dark.surface-raised}"
    textColor: "{colors.dark.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.lg}"
    padding: 4px
  toast-monograph:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.lg}"
    padding: 14px
  toast-monograph-dark:
    backgroundColor: "{colors.dark.surface-raised}"
    textColor: "{colors.dark.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.lg}"
    padding: 14px
  empty-state-ivory:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.xl}"
    padding: 32px
  empty-state-accent:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.body-md}"
    rounded: "{rounded.xl}"
    padding: 32px
  select-trigger:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: 12px
    height: 36px
  kbd-keycap:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface-secondary}"
    typography: "{typography.label-meta}"
    rounded: "{rounded.xs}"
    padding: 6px
  avatar-monogram:
    backgroundColor: "{colors.light.surface-sunken}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-sm}"
    rounded: "{rounded.full}"
    size: 32px
  drawer-panel:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-md}"
    width: 380px
    padding: 24px
  command-palette:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-md}"
    rounded: "{rounded.lg}"
    width: 520px
  callout-banner:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.lg}"
    padding: 16px
  number-stepper:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.metric-tabular}"
    rounded: "{rounded.sm}"
    height: 36px
  chip-default:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-sm}"
    rounded: "{rounded.xs}"
    height: 26px
  chip-selected:
    backgroundColor: "{colors.light.ink-action}"
    textColor: "{colors.light.on-ink-action}"
    typography: "{typography.label-sm}"
    rounded: "{rounded.xs}"
    height: 26px
  code-panel:
    backgroundColor: "{colors.light.surface-sunken}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.metric-tabular}"
    rounded: "{rounded.lg}"
    padding: 14px
  calendar-panel:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.metric-tabular}"
    rounded: "{rounded.lg}"
    width: 268px
    padding: 14px
  otp-cell:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.metric-tabular}"
    rounded: "{rounded.sm}"
    width: 40px
    height: 44px
  toolbar-strip:
    backgroundColor: "{colors.light.surface-raised}"
    textColor: "{colors.light.on-surface}"
    typography: "{typography.label-sm}"
    rounded: "{rounded.lg}"
    height: 42px
```

## Do's and Don'ts

- **Do** keep roughly 92% of every screen achromatic (porcelain ivory or velvet ink) so the accent pigment remains rare and intentional.
- **Do** invest craft in physical micro-details: `6px / 10px` proportions, `1px` low-opacity ink rims, subtle top-edge highlights, calibrated ruler ticks, and soft precision focus halos.
- **Do** lay out content directly on open canvas with whitespace and single hairline dividers before reaching for a card container.
- **Don't** tint everyday checkboxes, toggles, or sidebar selection washes with bright primary blue; keep everyday chrome monochrome ink and ivory.
- **Don't** add large decorative illustrations, glowing background blobs, rainbow badge clusters, frosted glass blur, or thick left-edge accent stripes (> 1px).
- **Don't** tint light ivory surfaces into muddy sepia beige, or drop harsh pure-white cards into dark mode chrome.
- **Don't** apply negative letter spacing to Chinese text or animate instant keyboard interactions.