//! Zero-dependency OKLCH perceptual color scale generator (Tailwind-style 50–950).
//!
//! Given any sRGB seed (`0xRRGGBB`), [`ColorScale::from_seed`] converts it into
//! Björn Ottosson's OKLCH perceptual space, anchors the exact seed pigment at its
//! closest lightness step, computes a smooth 11-step ramp (`50..=950`) with
//! chroma-preserving sRGB gamut mapping, and derives WCAG AA-verified light and
//! dark accent roles for [`crate::theme::ThemeColors`].

use nsh_core::prelude::*;

/// Standard 11-step shade ladder (`50..=950`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Shade {
    S50 = 0,
    S100 = 1,
    S200 = 2,
    S300 = 3,
    S400 = 4,
    S500 = 5,
    S600 = 6,
    S700 = 7,
    S800 = 8,
    S900 = 9,
    S950 = 10,
}

impl Shade {
    /// All 11 shades ordered from lightest (`50`) to darkest (`950`).
    pub const ALL: [Self; 11] = [
        Self::S50,
        Self::S100,
        Self::S200,
        Self::S300,
        Self::S400,
        Self::S500,
        Self::S600,
        Self::S700,
        Self::S800,
        Self::S900,
        Self::S950,
    ];

    /// Zero-based index into [`Shade::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Numeric Tailwind-style step (`50`, `100`, …, `950`).
    pub const fn number(self) -> u16 {
        match self {
            Self::S50 => 50,
            Self::S100 => 100,
            Self::S200 => 200,
            Self::S300 => 300,
            Self::S400 => 400,
            Self::S500 => 500,
            Self::S600 => 600,
            Self::S700 => 700,
            Self::S800 => 800,
            Self::S900 => 900,
            Self::S950 => 950,
        }
    }

    /// Static display label (`"50"`, `"100"`, …, `"950"`).
    pub const fn label(self) -> &'static str {
        match self {
            Self::S50 => "50",
            Self::S100 => "100",
            Self::S200 => "200",
            Self::S300 => "300",
            Self::S400 => "400",
            Self::S500 => "500",
            Self::S600 => "600",
            Self::S700 => "700",
            Self::S800 => "800",
            Self::S900 => "900",
            Self::S950 => "950",
        }
    }

    /// Convert a `0..=10` index back into a [`Shade`].
    pub const fn from_index(idx: usize) -> Self {
        Self::ALL[if idx < 11 { idx } else { 10 }]
    }
}

/// Perceptual color coordinates in OKLCH (`L ∈ [0, 1]`, `C ≥ 0`, `H ∈ [0, 360)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    /// Perceptual lightness (`0.0` black .. `1.0` white).
    pub l: f32,
    /// Perceptual chroma (`0.0` achromatic gray .. `~0.37` vivid sRGB primaries).
    pub c: f32,
    /// Hue angle in degrees (`0.0..360.0`).
    pub h: f32,
}

impl Oklch {
    /// Convert a 24-bit sRGB color (`0xRRGGBB`) to OKLCH.
    pub fn from_srgb_hex(hex: u32) -> Self {
        let (l, c, h) = srgb_hex_to_oklch(hex);
        Self {
            l: l as f32,
            c: c as f32,
            h: h as f32,
        }
    }

    /// Convert this OKLCH coordinate into the nearest in-gamut 24-bit sRGB color
    /// while strictly preserving lightness `L` and hue `H`.
    pub fn to_srgb_hex(self) -> u32 {
        oklch_to_srgb_hex_gamut_mapped(self.l as f64, self.c as f64, self.h as f64)
    }
}

/// One computed step in an 11-step [`ColorScale`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swatch {
    pub shade: Shade,
    pub hex: u32,
    pub oklch: Oklch,
}

impl Swatch {
    /// Resolve this swatch as an `nsh_core` [`Hsla`] color.
    pub fn hsla(self) -> Hsla {
        hex_hsla(self.hex)
    }

    /// Uppercase `#RRGGBB` string representation.
    pub fn hex_string(self) -> String {
        format!("#{:06X}", self.hex)
    }
}

/// Complete 11-step (`50..=950`) OKLCH color scale derived from a single seed color.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorScale {
    /// Original 24-bit sRGB seed (`0xRRGGBB`).
    pub seed: u32,
    /// Shade step where the exact seed pigment is anchored.
    pub anchor: Shade,
    /// Ordered 11-step swatches (`50..=950`).
    pub swatches: [Swatch; 11],
}

/// Target OKLCH lightness anchors for Tailwind-style `50..=950` ramps.
const BASE_LIGHTNESS: [f64; 11] = [
    0.972, // 50
    0.935, // 100
    0.868, // 200
    0.778, // 300
    0.675, // 400
    0.575, // 500
    0.485, // 600
    0.405, // 700
    0.335, // 800
    0.270, // 900
    0.195, // 950
];

/// Smooth bell-shaped chroma profile across `50..=950` so pale tints stay airy,
/// mid tones express full pigment richness, and deep tones stay grounded.
const CHROMA_WEIGHT: [f64; 11] = [
    0.14, // 50
    0.28, // 100
    0.48, // 200
    0.68, // 300
    0.86, // 400
    1.00, // 500
    1.00, // 600
    0.92, // 700
    0.78, // 800
    0.62, // 900
    0.44, // 950
];

impl ColorScale {
    /// Generate an 11-step (`50..=950`) OKLCH color scale from any 24-bit sRGB seed.
    pub fn from_seed(seed: u32) -> Self {
        let seed = seed & 0x00FF_FFFF;
        let (seed_l, seed_c, seed_h) = srgb_hex_to_oklch(seed);

        // Anchor the exact seed at the shade with the closest perceptual lightness.
        let mut anchor_idx = 0usize;
        let mut best_dist = f64::INFINITY;
        for (i, &base_l) in BASE_LIGHTNESS.iter().enumerate() {
            let d = (base_l - seed_l).abs();
            if d < best_dist {
                best_dist = d;
                anchor_idx = i;
            }
        }
        let anchor = Shade::from_index(anchor_idx);

        // Smooth piecewise-linear lightness curve anchored exactly at `seed_l`.
        let top_l = if seed_l >= BASE_LIGHTNESS[0] {
            (seed_l + 0.015).min(0.992)
        } else {
            BASE_LIGHTNESS[0]
        };
        let bot_l = if seed_l <= BASE_LIGHTNESS[10] {
            (seed_l * 0.55).max(0.11)
        } else {
            BASE_LIGHTNESS[10]
        };

        let mut target_l = [0.0f64; 11];
        target_l[anchor_idx] = seed_l;
        if anchor_idx > 0 {
            let span = (BASE_LIGHTNESS[0] - BASE_LIGHTNESS[anchor_idx]).max(1e-6);
            for i in 0..anchor_idx {
                let t = (BASE_LIGHTNESS[i] - BASE_LIGHTNESS[anchor_idx]) / span;
                target_l[i] = seed_l + t * (top_l - seed_l);
            }
        }
        if anchor_idx < 10 {
            let span = (BASE_LIGHTNESS[anchor_idx] - BASE_LIGHTNESS[10]).max(1e-6);
            for i in (anchor_idx + 1)..11 {
                let t = (BASE_LIGHTNESS[anchor_idx] - BASE_LIGHTNESS[i]) / span;
                target_l[i] = seed_l - t * (seed_l - bot_l);
            }
        }

        // Normalize peak chroma from the seed's chroma at its anchored shade.
        let peak_c = if seed_c < 1e-4 {
            0.0
        } else {
            (seed_c / CHROMA_WEIGHT[anchor_idx]).min(0.32)
        };

        let mut swatches = [Swatch {
            shade: Shade::S50,
            hex: 0,
            oklch: Oklch {
                l: 0.0,
                c: 0.0,
                h: 0.0,
            },
        }; 11];

        for i in 0..11 {
            let shade = Shade::from_index(i);
            if i == anchor_idx {
                swatches[i] = Swatch {
                    shade,
                    hex: seed,
                    oklch: Oklch {
                        l: seed_l as f32,
                        c: seed_c as f32,
                        h: seed_h as f32,
                    },
                };
            } else {
                let l = target_l[i].clamp(0.0, 1.0);
                let c = peak_c * CHROMA_WEIGHT[i];
                let hex = oklch_to_srgb_hex_gamut_mapped(l, c, seed_h);
                let (actual_l, actual_c, actual_h) = srgb_hex_to_oklch(hex);
                swatches[i] = Swatch {
                    shade,
                    hex,
                    oklch: Oklch {
                        l: actual_l as f32,
                        c: actual_c as f32,
                        h: actual_h as f32,
                    },
                };
            }
        }

        Self {
            seed,
            anchor,
            swatches,
        }
    }

    /// Look up a swatch by [`Shade`].
    pub const fn get(&self, shade: Shade) -> Swatch {
        self.swatches[shade.index()]
    }

    /// Look up a swatch by `0..=10` index.
    pub const fn by_index(&self, idx: usize) -> Swatch {
        self.swatches[if idx < 11 { idx } else { 10 }]
    }

    /// 24-bit sRGB hex value for `shade`.
    pub const fn hex(&self, shade: Shade) -> u32 {
        self.swatches[shade.index()].hex
    }

    /// Resolved [`Hsla`] color for `shade`.
    pub fn hsla(&self, shade: Shade) -> Hsla {
        hex_hsla(self.hex(shade))
    }

    /// Slice of all 11 swatches (`50..=950`).
    pub const fn swatches(&self) -> &[Swatch; 11] {
        &self.swatches
    }

    /// Whether the seed is effectively achromatic (e.g. Obsidian / neutral gray).
    pub fn is_achromatic(&self) -> bool {
        self.get(self.anchor).oklch.c < 0.025
    }
}

/// Adaptive light/dark accent roles automatically derived from a [`ColorScale`].
#[derive(Debug, Clone, PartialEq)]
pub struct AccentTokens {
    pub accent: AdaptiveColor,
    pub accent_hover: AdaptiveColor,
    pub accent_pressed: AdaptiveColor,
    pub on_accent: AdaptiveColor,
    pub accent_text: AdaptiveColor,
    pub accent_halo: AdaptiveColor,
    pub accent_subtle: AdaptiveColor,
    pub accent_border: AdaptiveColor,
}

const LIGHT_INK_HEX: u32 = 0xFAF9F6;
const DARK_INK_HEX: u32 = 0x0C0E13;
const LIGHT_SURFACE_HEX: u32 = 0xFAF9F6;
const DARK_SURFACE_HEX: u32 = 0x0C0E13;
const DARK_RAISED_HEX: u32 = 0x13161F;

#[inline]
fn hex_hsla(hex: u32) -> Hsla {
    Hsla::from(rgb(hex))
}

fn best_on_ink(bg_hex: u32) -> (u32, f32) {
    let bg = hex_hsla(bg_hex);
    let light_ratio = hex_hsla(LIGHT_INK_HEX).contrast_ratio(bg);
    let dark_ratio = hex_hsla(DARK_INK_HEX).contrast_ratio(bg);
    if light_ratio >= dark_ratio {
        (LIGHT_INK_HEX, light_ratio)
    } else {
        (DARK_INK_HEX, dark_ratio)
    }
}

fn hex_with_alpha(hex: u32, alpha: u8) -> Hsla {
    Hsla::from(rgba(((hex & 0x00FF_FFFF) << 8) | (alpha as u32)))
}

impl ColorScale {
    /// Pick distinct hover and pressed shades that keep `on_ink` at WCAG AA (`>= 4.5:1`).
    fn interactive_steps(&self, base_idx: usize, on_ink: u32) -> (u32, u32) {
        let base_hex = self.by_index(base_idx).hex;
        let ink = hex_hsla(on_ink);
        // Darker steps strengthen contrast against light ink; lighter steps against dark ink.
        let primary_dir: isize = if on_ink == LIGHT_INK_HEX { 1 } else { -1 };

        let collect = |dir: isize| -> Vec<u32> {
            let mut out = Vec::new();
            for dist in 1..=10isize {
                let idx = base_idx as isize + dir * dist;
                if !(0..=10).contains(&idx) {
                    break;
                }
                let hex = self.by_index(idx as usize).hex;
                if hex != base_hex
                    && !out.contains(&hex)
                    && ink.contrast_ratio(hex_hsla(hex)) >= 4.5
                {
                    out.push(hex);
                    if out.len() == 2 {
                        break;
                    }
                }
            }
            out
        };

        let primary = collect(primary_dir);
        if primary.len() == 2 {
            return (primary[0], primary[1]);
        }
        // Near either end of the ramp (e.g. Obsidian light 950 / dark 100), fall back to the
        // opposite direction so hover and pressed progress monotonically.
        let opposite = collect(-primary_dir);
        if opposite.len() == 2 {
            return (opposite[0], opposite[1]);
        }
        let mut combined = primary;
        for hex in opposite {
            if !combined.contains(&hex) {
                combined.push(hex);
                if combined.len() == 2 {
                    return (combined[0], combined[1]);
                }
            }
        }
        let hover = combined.first().copied().unwrap_or(base_hex);
        let pressed = combined.get(1).copied().unwrap_or(hover);
        (hover, pressed)
    }

    /// Derive all adaptive light/dark accent tokens from this 11-step OKLCH scale,
    /// enforcing WCAG AA (`>= 4.5:1`) for `on_accent` (across rest, hover, and
    /// pressed states) and `accent_text`.
    pub fn derive_accent_tokens(&self) -> AccentTokens {
        let light_surface = hex_hsla(LIGHT_SURFACE_HEX);
        let dark_surface = hex_hsla(DARK_SURFACE_HEX);
        let dark_raised = hex_hsla(DARK_RAISED_HEX);
        let achromatic = self.is_achromatic();
        let anchor_idx = self.anchor.index();

        // 1. Light-mode solid accent (prefer the seed anchor when mid-to-deep).
        let mut light_idx = anchor_idx.clamp(5, 10);
        if best_on_ink(self.by_index(light_idx).hex).1 < 4.5 {
            light_idx = (5..=10)
                .filter(|&i| best_on_ink(self.by_index(i).hex).1 >= 4.5)
                .min_by_key(|&i| i.abs_diff(light_idx))
                .unwrap_or(7);
        }
        let light_accent = self.by_index(light_idx).hex;
        let (light_on_accent, _) = best_on_ink(light_accent);
        let (light_hover, light_pressed) = self.interactive_steps(light_idx, light_on_accent);

        // 2. Dark-mode solid accent.
        let dark_idx = if achromatic && anchor_idx >= 7 {
            // Dark achromatic seed (Obsidian): invert to light porcelain steps in dark mode.
            1
        } else {
            // Chromatic seed: lift 1 step lighter than light mode for luminance on velvet ink,
            // while ensuring WCAG AA contrast for `on_accent` and clear separation from dark bg.
            let preferred = light_idx.saturating_sub(1).clamp(4, 6);
            if best_on_ink(self.by_index(preferred).hex).1 >= 4.5
                && hex_hsla(self.by_index(preferred).hex).contrast_ratio(dark_surface) >= 2.4
            {
                preferred
            } else {
                (2..=7)
                    .filter(|&i| {
                        let hex = self.by_index(i).hex;
                        best_on_ink(hex).1 >= 4.5
                            && hex_hsla(hex).contrast_ratio(dark_surface) >= 2.4
                    })
                    .min_by_key(|&i| i.abs_diff(preferred))
                    .unwrap_or(4)
            }
        };
        let dark_accent = self.by_index(dark_idx).hex;
        let (dark_on_accent, _) = best_on_ink(dark_accent);
        let (dark_hover, dark_pressed) = self.interactive_steps(dark_idx, dark_on_accent);

        // 3. Accent text (guaranteed >= 4.5:1 on both surface and raised surface).
        let mut light_text_idx = light_idx;
        while light_text_idx < 10
            && hex_hsla(self.by_index(light_text_idx).hex).contrast_ratio(light_surface) < 4.5
        {
            light_text_idx += 1;
        }
        let light_text = self.by_index(light_text_idx).hex;

        let mut dark_text_idx = if achromatic && anchor_idx >= 7 {
            1
        } else {
            dark_idx.min(4)
        };
        while dark_text_idx > 0
            && (hex_hsla(self.by_index(dark_text_idx).hex).contrast_ratio(dark_surface) < 4.5
                || hex_hsla(self.by_index(dark_text_idx).hex).contrast_ratio(dark_raised) < 4.5)
        {
            dark_text_idx -= 1;
        }
        let dark_text = self.by_index(dark_text_idx).hex;

        // 4. Subtle tinted surface, accent border, and focus halo derived from the ramp.
        let light_subtle = self.hex(Shade::S50);
        let dark_subtle = self.hex(Shade::S950);
        let light_border = self.hex(Shade::S200);
        let dark_border = self.hex(Shade::S800);

        AccentTokens {
            accent: AdaptiveColor::rgb(light_accent, dark_accent),
            accent_hover: AdaptiveColor::rgb(light_hover, dark_hover),
            accent_pressed: AdaptiveColor::rgb(light_pressed, dark_pressed),
            on_accent: AdaptiveColor::rgb(light_on_accent, dark_on_accent),
            accent_text: AdaptiveColor::rgb(light_text, dark_text),
            accent_halo: AdaptiveColor::new(
                hex_with_alpha(light_text, 0x26),
                hex_with_alpha(dark_text, 0x38),
            ),
            accent_subtle: AdaptiveColor::rgb(light_subtle, dark_subtle),
            accent_border: AdaptiveColor::rgb(light_border, dark_border),
        }
    }
}

// ---------------------------------------------------------------------------
// OKLab / OKLCH <-> sRGB conversion (Björn Ottosson) + gamut mapping
// ---------------------------------------------------------------------------

#[inline]
fn srgb_to_linear(u: f64) -> f64 {
    if u <= 0.04045 {
        u / 12.92
    } else {
        ((u + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    if u <= 0.0031308 {
        12.92 * u
    } else {
        1.055 * u.powf(1.0 / 2.4) - 0.055
    }
}

fn srgb_hex_to_oklch(hex: u32) -> (f64, f64, f64) {
    let r = srgb_to_linear(((hex >> 16) & 0xFF) as f64 / 255.0);
    let g = srgb_to_linear(((hex >> 8) & 0xFF) as f64 / 255.0);
    let b = srgb_to_linear((hex & 0xFF) as f64 / 255.0);

    let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;

    let l_ = l.cbrt();
    let m_ = m.cbrt();
    let s_ = s.cbrt();

    let ok_l = 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_;
    let ok_a = 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_;
    let ok_b = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_;

    let c = (ok_a * ok_a + ok_b * ok_b).sqrt();
    let h = if c < 1e-6 {
        0.0
    } else {
        ok_b.atan2(ok_a).to_degrees().rem_euclid(360.0)
    };
    (ok_l, c, h)
}

#[inline]
fn oklch_to_linear_srgb(l: f64, c: f64, h_deg: f64) -> (f64, f64, f64) {
    let h_rad = h_deg.to_radians();
    let a = c * h_rad.cos();
    let b = c * h_rad.sin();

    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.2914855480 * b;

    let l3 = l_ * l_ * l_;
    let m3 = m_ * m_ * m_;
    let s3 = s_ * s_ * s_;

    let r = 4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3;
    let g = -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3;
    let b = -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3;
    (r, g, b)
}

#[inline]
fn in_srgb_gamut(r: f64, g: f64, b: f64) -> bool {
    const EPS: f64 = 1e-5;
    r >= -EPS && r <= 1.0 + EPS && g >= -EPS && g <= 1.0 + EPS && b >= -EPS && b <= 1.0 + EPS
}

fn oklch_to_srgb_hex_gamut_mapped(l: f64, c: f64, h_deg: f64) -> u32 {
    let l = l.clamp(0.0, 1.0);
    let c = c.max(0.0);

    let (mut r, mut g, mut b) = oklch_to_linear_srgb(l, c, h_deg);
    if !in_srgb_gamut(r, g, b) {
        // Binary search maximum in-gamut chroma at fixed (L, H) so lightness and hue never drift.
        let mut lo = 0.0;
        let mut hi = c;
        for _ in 0..24 {
            let mid = 0.5 * (lo + hi);
            let (mr, mg, mb) = oklch_to_linear_srgb(l, mid, h_deg);
            if in_srgb_gamut(mr, mg, mb) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (r, g, b) = oklch_to_linear_srgb(l, lo, h_deg);
    }

    let r8 = (linear_to_srgb(r) * 255.0).round().clamp(0.0, 255.0) as u32;
    let g8 = (linear_to_srgb(g) * 255.0).round().clamp(0.0, 255.0) as u32;
    let b8 = (linear_to_srgb(b) * 255.0).round().clamp(0.0, 255.0) as u32;
    (r8 << 16) | (g8 << 8) | b8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oklch_roundtrip_preserves_srgb_exactly() {
        for hex in [
            0x002FA7, 0xB93224, 0x1B5E43, 0x141518, 0xFAF9F6, 0x0C0E13, 0xEAB308, 0x7C3AED,
            0x06B6D4, 0xFFFFFF, 0x000000,
        ] {
            let oklch = Oklch::from_srgb_hex(hex);
            let back = oklch.to_srgb_hex();
            assert_eq!(
                back, hex,
                "roundtrip mismatch: #{hex:06X} -> {oklch:?} -> #{back:06X}"
            );
        }
    }

    #[test]
    fn scale_preserves_seed_and_is_monotonically_darker() {
        for seed in [
            0x002FA7, // Klein Blue
            0xB93224, // Vermilion
            0x1B5E43, // Forest
            0x141518, // Obsidian
            0xEAB308, // Amber/Yellow
            0x7C3AED, // Violet
            0x0EA5E9, // Sky
            0xEC4899, // Rose
            0x808080, // Pure neutral gray
        ] {
            let scale = ColorScale::from_seed(seed);
            assert_eq!(scale.get(scale.anchor).hex, seed);

            // Perceptual lightness must strictly decrease from 50 to 950.
            for pair in scale.swatches.windows(2) {
                assert!(
                    pair[0].oklch.l > pair[1].oklch.l,
                    "seed #{seed:06X}: shade {} (L={:.3}) not lighter than {} (L={:.3})",
                    pair[0].shade.label(),
                    pair[0].oklch.l,
                    pair[1].shade.label(),
                    pair[1].oklch.l,
                );
            }
        }
    }

    #[test]
    fn derived_accent_tokens_pass_wcag_aa_for_any_seed() {
        let light_bg = hex_hsla(LIGHT_SURFACE_HEX);
        let dark_bg = hex_hsla(DARK_SURFACE_HEX);
        let dark_raised = hex_hsla(DARK_RAISED_HEX);

        for seed in [
            0x002FA7, 0xB93224, 0x1B5E43, 0x141518, 0xEAB308, 0x22C55E, 0x06B6D4, 0x8B5CF6,
            0xF43F5E, 0xF97316, 0x64748B, 0xE0F2FE,
        ] {
            let scale = ColorScale::from_seed(seed);
            let tokens = scale.derive_accent_tokens();

            for (mode, on_accent, rest, hover, pressed) in [
                (
                    "light",
                    tokens.on_accent.light,
                    tokens.accent.light,
                    tokens.accent_hover.light,
                    tokens.accent_pressed.light,
                ),
                (
                    "dark",
                    tokens.on_accent.dark,
                    tokens.accent.dark,
                    tokens.accent_hover.dark,
                    tokens.accent_pressed.dark,
                ),
            ] {
                for (state, bg) in [("rest", rest), ("hover", hover), ("pressed", pressed)] {
                    let ratio = on_accent.contrast_ratio(bg);
                    assert!(
                        ratio >= 4.5,
                        "seed #{seed:06X}: {mode} on_accent {state} contrast {ratio:.2} < 4.5"
                    );
                }
                assert_ne!(
                    rest, hover,
                    "seed #{seed:06X}: {mode} accent hover matches rest"
                );
                assert_ne!(
                    rest, pressed,
                    "seed #{seed:06X}: {mode} accent pressed matches rest"
                );
                assert_ne!(
                    hover, pressed,
                    "seed #{seed:06X}: {mode} accent pressed matches hover"
                );
            }
            assert!(
                tokens.accent_text.light.contrast_ratio(light_bg) >= 4.5,
                "seed #{seed:06X}: light accent_text contrast < 4.5"
            );
            assert!(
                tokens.accent_text.dark.contrast_ratio(dark_bg) >= 4.5,
                "seed #{seed:06X}: dark accent_text on surface contrast < 4.5"
            );
            assert!(
                tokens.accent_text.dark.contrast_ratio(dark_raised) >= 4.5,
                "seed #{seed:06X}: dark accent_text on raised surface contrast < 4.5"
            );
        }
    }
}
