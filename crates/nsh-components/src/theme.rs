//! Normative design tokens mirroring `docs/design-system/DESIGN.md`.
//!
//! The palette follows a 92-6-2 discipline: 92% achromatic porcelain ivory
//! (light) or velvet indigo-ink (dark), 6% subtle surface stepping and 1px
//! hairlines, and 2% swappable mineral accent (defaulting to International
//! Klein Blue `#002FA7`).

use nsh_core::prelude::*;

use crate::palette::ColorScale;

/// Curated mineral accent presets (or any custom sRGB seed) whose full 11-step
/// (`50..=950`) OKLCH color scale and light/dark accent tokens are computed
/// automatically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AccentPreset {
    /// International Klein Blue (`#002FA7`).
    #[default]
    KleinBlue,
    /// Editorial Vermilion (`#B93224`).
    Vermilion,
    /// Deep Malachite Forest (`#1B5E43`).
    Forest,
    /// Pure Achromatic Obsidian (`#141518`).
    Obsidian,
    /// Arbitrary 24-bit sRGB seed (`0xRRGGBB`) expanded into a full OKLCH scale.
    Custom(u32),
}

impl AccentPreset {
    /// The four curated NSH Monograph mineral presets.
    pub const ALL: [Self; 4] = [
        Self::KleinBlue,
        Self::Vermilion,
        Self::Forest,
        Self::Obsidian,
    ];

    /// Display label for pickers and previews.
    pub const fn label(self) -> &'static str {
        match self {
            Self::KleinBlue => "Klein Blue",
            Self::Vermilion => "Vermilion",
            Self::Forest => "Forest",
            Self::Obsidian => "Obsidian",
            Self::Custom(_) => "Custom",
        }
    }

    /// 24-bit sRGB seed color (`0xRRGGBB`) used to generate the OKLCH ramp.
    pub const fn seed(self) -> u32 {
        match self {
            Self::KleinBlue => 0x002FA7,
            Self::Vermilion => 0xB93224,
            Self::Forest => 0x1B5E43,
            Self::Obsidian => 0x141518,
            Self::Custom(hex) => hex & 0x00FF_FFFF,
        }
    }

    /// Compute the full 11-step (`50..=950`) OKLCH color scale for this preset.
    pub fn scale(self) -> ColorScale {
        ColorScale::from_seed(self.seed())
    }
}

/// Adaptive light/dark color tokens for NSH Monograph.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeColors {
    // Swappable signature accent — computed automatically from `accent_scale`
    pub accent_scale: ColorScale,
    pub accent: AdaptiveColor,
    pub accent_hover: AdaptiveColor,
    pub accent_pressed: AdaptiveColor,
    pub on_accent: AdaptiveColor,
    pub accent_text: AdaptiveColor,
    pub accent_halo: AdaptiveColor,
    pub accent_subtle: AdaptiveColor,
    pub accent_border: AdaptiveColor,

    // Achromatic grounds & surfaces
    pub surface: AdaptiveColor,
    pub surface_raised: AdaptiveColor,
    pub surface_sunken: AdaptiveColor,
    pub surface_hover: AdaptiveColor,

    // Everyday monochrome control spine
    pub ink_action: AdaptiveColor,
    pub ink_action_hover: AdaptiveColor,
    pub on_ink_action: AdaptiveColor,

    // Text hierarchy
    pub on_surface: AdaptiveColor,
    pub on_surface_secondary: AdaptiveColor,
    pub on_surface_muted: AdaptiveColor,

    // Hairline borders
    pub border: AdaptiveColor,
    pub border_control: AdaptiveColor,
    pub border_subtle: AdaptiveColor,

    // Editorial seals
    pub vermilion: AdaptiveColor,
    pub vermilion_hover: AdaptiveColor,
    pub on_vermilion: AdaptiveColor,
    pub gold: AdaptiveColor,
    pub gold_fill: AdaptiveColor,
    pub on_gold_fill: AdaptiveColor,

    // Dedicated semantic roles
    pub success: AdaptiveColor,
    pub on_success: AdaptiveColor,
    pub warning: AdaptiveColor,
    pub on_warning: AdaptiveColor,
    pub error: AdaptiveColor,
    pub on_error: AdaptiveColor,
    pub error_halo: AdaptiveColor,

    // Tooltip inverted surface
    pub tooltip_bg: AdaptiveColor,
    pub tooltip_fg: AdaptiveColor,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self::with_accent(AccentPreset::KleinBlue)
    }
}

impl ThemeColors {
    /// Build the normative palette with a specific mineral accent preset,
    /// computing its 11-step OKLCH color scale and deriving all `accent_*` roles.
    pub fn with_accent(preset: AccentPreset) -> Self {
        Self::with_seed(preset.seed())
    }

    /// Build the normative palette from any 24-bit sRGB seed (`0xRRGGBB`),
    /// computing its 11-step OKLCH color scale and deriving all `accent_*` roles.
    pub fn with_seed(seed: u32) -> Self {
        let accent_scale = ColorScale::from_seed(seed);
        let derived = accent_scale.derive_accent_tokens();

        Self {
            accent_scale,
            accent: derived.accent,
            accent_hover: derived.accent_hover,
            accent_pressed: derived.accent_pressed,
            on_accent: derived.on_accent,
            accent_text: derived.accent_text,
            accent_halo: derived.accent_halo,
            accent_subtle: derived.accent_subtle,
            accent_border: derived.accent_border,

            surface: AdaptiveColor::rgb(0xFAF9F6, 0x0C0E13),
            surface_raised: AdaptiveColor::rgb(0xFFFFFF, 0x13161F),
            surface_sunken: AdaptiveColor::rgb(0xF2F1ED, 0x080A0E),
            surface_hover: AdaptiveColor::rgb(0xEAE9E4, 0x1A1E2A),

            ink_action: AdaptiveColor::rgb(0x141518, 0xF0EFEA),
            ink_action_hover: AdaptiveColor::rgb(0x26282E, 0xE2E0D8),
            on_ink_action: AdaptiveColor::rgb(0xFAF9F6, 0x0C0E13),

            on_surface: AdaptiveColor::rgb(0x141518, 0xF0EFEA),
            on_surface_secondary: AdaptiveColor::rgb(0x555862, 0xA7ACB9),
            on_surface_muted: AdaptiveColor::rgb(0x696D78, 0x8A90A0),

            border: AdaptiveColor::rgb(0xE5E4DF, 0x222634),
            border_control: AdaptiveColor::rgb(0xCFCED0, 0x343A4D),
            border_subtle: AdaptiveColor::rgb(0xEFEFE9, 0x171A24),

            vermilion: AdaptiveColor::rgb(0xB93224, 0xE56652),
            vermilion_hover: AdaptiveColor::rgb(0x9E281B, 0xD25542),
            on_vermilion: AdaptiveColor::rgb(0xFAF9F6, 0x0C0E13),
            gold: AdaptiveColor::rgb(0x7A5A17, 0xD8B970),
            gold_fill: AdaptiveColor::rgb(0xC9A55A, 0xD8B970),
            on_gold_fill: AdaptiveColor::rgb(0x141518, 0x0C0E13),

            success: AdaptiveColor::rgb(0x1E6B47, 0x3A9D6D),
            on_success: AdaptiveColor::rgb(0xFAF9F6, 0x0C0E13),
            warning: AdaptiveColor::rgb(0x8A540E, 0xD89B42),
            on_warning: AdaptiveColor::rgb(0xFAF9F6, 0x0C0E13),
            error: AdaptiveColor::rgb(0xA82424, 0xE56652),
            on_error: AdaptiveColor::rgb(0xFAF9F6, 0x0C0E13),
            error_halo: AdaptiveColor::new(rgba(0xA8242420), rgba(0xE5665238)),

            tooltip_bg: AdaptiveColor::rgb(0x141518, 0xF0EFEA),
            tooltip_fg: AdaptiveColor::rgb(0xFAF9F6, 0x0C0E13),
        }
    }
}

/// Tight, architectural corner-radius scale (`4 / 6 / 8 / 10 / 14 / full`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeRadii {
    pub none: Points,
    /// `4px`: badges, checkboxes, segmented thumbs, small (`28px`) buttons.
    pub xs: Points,
    /// `6px`: standard (`34px`) buttons, text inputs, menu items, segmented trays.
    pub sm: Points,
    /// `8px`: large (`40px`) buttons and medium control containers.
    pub md: Points,
    /// `10px`: cards, dialogs, popovers, data tables.
    pub lg: Points,
    /// `14px`: window frames and pure pigment plates.
    pub xl: Points,
    pub full: Points,
}

impl Default for ThemeRadii {
    fn default() -> Self {
        Self {
            none: px(0.0),
            xs: px(4.0),
            sm: px(6.0),
            md: px(8.0),
            lg: px(10.0),
            xl: px(14.0),
            full: px(9999.0),
        }
    }
}

/// 8px spatial rhythm with a 4px micro-step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeSpacing {
    pub xxs: Points,
    pub xs: Points,
    pub sm: Points,
    pub md: Points,
    pub lg: Points,
    pub xl: Points,
    pub xxl: Points,
    pub sidebar_width: Points,
}

impl Default for ThemeSpacing {
    fn default() -> Self {
        Self {
            xxs: px(4.0),
            xs: px(8.0),
            sm: px(12.0),
            md: px(16.0),
            lg: px(24.0),
            xl: px(32.0),
            xxl: px(48.0),
            sidebar_width: px(228.0),
        }
    }
}

/// Typography families and core size tokens.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeTypography {
    pub font_sans: SharedString,
    pub font_mono: SharedString,
    pub display: Points,
    pub headline_lg: Points,
    pub headline_md: Points,
    pub title: Points,
    pub body_md: Points,
    pub body_sm: Points,
    pub label_md: Points,
    pub label_sm: Points,
    pub label_meta: Points,
}

impl Default for ThemeTypography {
    fn default() -> Self {
        Self {
            font_sans: SharedString::new_static("SF Pro Text"),
            font_mono: SharedString::new_static("SF Mono"),
            display: px(36.0),
            headline_lg: px(24.0),
            headline_md: px(18.0),
            title: px(15.0),
            body_md: px(14.0),
            body_sm: px(13.0),
            label_md: px(13.0),
            label_sm: px(12.0),
            label_meta: px(11.0),
        }
    }
}

/// Frequency-governed motion timings (in milliseconds).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeMotion {
    pub state_change_ms: f32,
    pub popover_enter_ms: f32,
    pub surface_enter_ms: f32,
    pub surface_exit_ms: f32,
}

impl Default for ThemeMotion {
    fn default() -> Self {
        Self {
            state_change_ms: 110.0,
            popover_enter_ms: 150.0,
            surface_enter_ms: 220.0,
            surface_exit_ms: 140.0,
        }
    }
}

/// Complete NSH Monograph theme.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub accent_preset: AccentPreset,
    pub colors: ThemeColors,
    pub radii: ThemeRadii,
    pub spacing: ThemeSpacing,
    pub typography: ThemeTypography,
    pub motion: ThemeMotion,
}

impl Default for Theme {
    fn default() -> Self {
        Self::with_accent(AccentPreset::KleinBlue)
    }
}

impl Theme {
    /// Create an NSH Monograph theme using the chosen mineral accent preset.
    pub fn with_accent(preset: AccentPreset) -> Self {
        Self {
            accent_preset: preset,
            colors: ThemeColors::with_accent(preset),
            radii: ThemeRadii::default(),
            spacing: ThemeSpacing::default(),
            typography: ThemeTypography::default(),
            motion: ThemeMotion::default(),
        }
    }

    /// Create an NSH Monograph theme from any 24-bit sRGB accent seed (`0xRRGGBB`).
    pub fn with_seed(seed: u32) -> Self {
        Self::with_accent(AccentPreset::Custom(seed & 0x00FF_FFFF))
    }

    /// Appearance-safe physical machined top rim + tight contact shadow for raised cards.
    pub fn card_shadows() -> [BoxShadow; 2] {
        [
            BoxShadow {
                offset_x: px(0.0),
                offset_y: px(1.0),
                blur: px(0.0),
                spread: px(0.0),
                color: rgba(0xFFFFFF16).to_packed(),
                inset: true,
            },
            BoxShadow {
                offset_x: px(0.0),
                offset_y: px(1.0),
                blur: px(2.0),
                spread: px(0.0),
                color: rgba(0x14151812).to_packed(),
                inset: false,
            },
        ]
    }

    /// Appearance-safe subtle top rim + tight contact shadow for solid buttons and plates.
    pub fn solid_button_shadows() -> [BoxShadow; 2] {
        [
            BoxShadow {
                offset_x: px(0.0),
                offset_y: px(1.0),
                blur: px(0.0),
                spread: px(0.0),
                color: rgba(0xFFFFFF20).to_packed(),
                inset: true,
            },
            BoxShadow {
                offset_x: px(0.0),
                offset_y: px(1.0),
                blur: px(2.0),
                spread: px(0.0),
                color: rgba(0x14151822).to_packed(),
                inset: false,
            },
        ]
    }

    /// Soft 3px precision focus halo around focused controls.
    pub fn focus_halo(&self, is_dark: bool) -> [BoxShadow; 1] {
        let hsla = if is_dark {
            self.colors.accent_halo.dark
        } else {
            self.colors.accent_halo.light
        };
        [BoxShadow {
            offset_x: px(0.0),
            offset_y: px(0.0),
            blur: px(0.0),
            spread: px(3.0),
            color: hsla.into(),
            inset: false,
        }]
    }

    /// Soft 3px error halo for invalid inputs.
    pub fn error_halo(&self, is_dark: bool) -> [BoxShadow; 1] {
        let hsla = if is_dark {
            self.colors.error_halo.dark
        } else {
            self.colors.error_halo.light
        };
        [BoxShadow {
            offset_x: px(0.0),
            offset_y: px(0.0),
            blur: px(0.0),
            spread: px(3.0),
            color: hsla.into(),
            inset: false,
        }]
    }
}

/// Read the active reactive [`Theme`] from subtree context or app global state.
pub fn theme() -> Theme {
    if let Some(local) = use_context::<Signal<Theme>>() {
        local.get()
    } else {
        global::<Theme>().get()
    }
}

/// Replace the app-wide [`Theme`].
pub fn set_theme(next: Theme) {
    global::<Theme>().set(next);
}

/// Switch the app-wide mineral accent preset while keeping all other tokens.
pub fn set_accent_preset(preset: AccentPreset) {
    global::<Theme>().set(Theme::with_accent(preset));
}

/// Switch the app-wide accent to an arbitrary 24-bit sRGB seed (`0xRRGGBB`).
pub fn set_accent_seed(seed: u32) {
    global::<Theme>().set(Theme::with_seed(seed));
}

/// Provide a scoped [`Theme`] override to descendant components.
pub fn provide_theme(initial: Theme) -> Signal<Theme> {
    let sig = signal(initial);
    provide_context(sig);
    sig
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_aa(name: &str, fg: Hsla, bg: Hsla, min: f32) {
        let ratio = fg.contrast_ratio(bg);
        assert!(
            ratio >= min,
            "{name} contrast ratio {ratio:.2} is below WCAG minimum {min:.1}"
        );
    }

    #[test]
    fn default_monograph_palette_passes_wcag_aa() {
        let t = Theme::default();
        let c = &t.colors;

        // Light mode pairs
        assert_aa("light ink on surface", c.on_surface.light, c.surface.light, 4.5);
        assert_aa("light secondary on surface", c.on_surface_secondary.light, c.surface.light, 4.5);
        assert_aa("light muted on surface", c.on_surface_muted.light, c.surface.light, 4.5);
        assert_aa("light on-ink-action", c.on_ink_action.light, c.ink_action.light, 4.5);
        assert_aa("light on-accent", c.on_accent.light, c.accent.light, 4.5);
        assert_aa("light accent-text on surface", c.accent_text.light, c.surface.light, 4.5);
        assert_aa("light on-vermilion", c.on_vermilion.light, c.vermilion.light, 4.5);
        assert_aa("light on-gold-fill", c.on_gold_fill.light, c.gold_fill.light, 4.5);
        assert_aa("light on-success", c.on_success.light, c.success.light, 4.5);
        assert_aa("light on-warning", c.on_warning.light, c.warning.light, 4.5);
        assert_aa("light on-error", c.on_error.light, c.error.light, 4.5);

        // Dark mode pairs
        assert_aa("dark ink on surface", c.on_surface.dark, c.surface.dark, 4.5);
        assert_aa("dark ink on raised", c.on_surface.dark, c.surface_raised.dark, 4.5);
        assert_aa("dark secondary on surface", c.on_surface_secondary.dark, c.surface.dark, 4.5);
        assert_aa("dark muted on raised", c.on_surface_muted.dark, c.surface_raised.dark, 4.5);
        assert_aa("dark on-ink-action", c.on_ink_action.dark, c.ink_action.dark, 4.5);
        assert_aa("dark on-accent", c.on_accent.dark, c.accent.dark, 4.5);
        assert_aa("dark accent-text on surface", c.accent_text.dark, c.surface.dark, 4.5);
        assert_aa("dark on-vermilion", c.on_vermilion.dark, c.vermilion.dark, 4.5);
        assert_aa("dark on-gold-fill", c.on_gold_fill.dark, c.gold_fill.dark, 4.5);
    }

    #[test]
    fn all_accent_presets_pass_wcag_aa() {
        for preset in [
            AccentPreset::KleinBlue,
            AccentPreset::Vermilion,
            AccentPreset::Forest,
            AccentPreset::Obsidian,
        ] {
            let c = ThemeColors::with_accent(preset);
            assert_aa("preset light on_accent", c.on_accent.light, c.accent.light, 4.5);
            assert_aa("preset dark on_accent", c.on_accent.dark, c.accent.dark, 4.5);
            assert_aa("preset light text", c.accent_text.light, c.surface.light, 4.5);
            assert_aa("preset dark text", c.accent_text.dark, c.surface.dark, 4.5);
        }
    }
}