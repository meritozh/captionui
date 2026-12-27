//! Strongly-typed visual primitives: [`Color`], [`Scheme`], [`Edges`], and [`FontVariant`].

use nsh_core::prelude::{Hsla, Rgba, SharedString};

use crate::scale::hsla_from_hex;
use crate::style::ColorChannel;

/// A concrete color or theme-aware color reference.
///
/// Unlike legacy stringly-typed color options, [`Color`] never guesses whether
/// a string is a color or a data column: constant colors always pass a [`Color`]
/// to `.fill(...)` / `.stroke(...)`, while data-encoded colors use `.fill_by(...)`
/// / `.stroke_by(...)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    /// An explicit HSLA color.
    Hsla(Hsla),
    /// The active theme's foreground color (adapts to light/dark mode).
    Current,
    /// The active theme's plot background color (adapts to light/dark mode).
    Background,
}

impl Color {
    /// The active theme's foreground ink color.
    pub const CURRENT: Self = Self::Current;
    /// The active theme's background color.
    pub const BACKGROUND: Self = Self::Background;

    /// Opaque black (`#000000`).
    pub const BLACK: Self = Self::Hsla(Hsla {
        h: 0.,
        s: 0.,
        l: 0.,
        a: 1.,
    });

    /// Opaque white (`#ffffff`).
    pub const WHITE: Self = Self::Hsla(Hsla {
        h: 0.,
        s: 0.,
        l: 1.,
        a: 1.,
    });

    /// Fully transparent (`rgba(0, 0, 0, 0)`).
    pub const TRANSPARENT: Self = Self::Hsla(Hsla {
        h: 0.,
        s: 0.,
        l: 0.,
        a: 0.,
    });

    /// Build an opaque color from a `0xRRGGBB` hex literal.
    pub fn hex(rgb: u32) -> Self {
        Self::Hsla(hsla_from_hex(rgb & 0x00ff_ffff))
    }

    /// Build a color from a `0xRRGGBBAA` hex literal.
    pub fn hexa(rgba: u32) -> Self {
        let rgb = (rgba >> 8) & 0x00ff_ffff;
        let a = (rgba & 0xff) as f32 / 255.0;
        let mut color = hsla_from_hex(rgb);
        color.a = a;
        Self::Hsla(color)
    }

    /// Build an opaque color from 8-bit RGB components.
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::hex(((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }

    /// Build a color from 8-bit RGBA components.
    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        let mut color = hsla_from_hex(((r as u32) << 16) | ((g as u32) << 8) | (b as u32));
        color.a = a as f32 / 255.0;
        Self::Hsla(color)
    }

    /// Build a color directly from HSLA components (`h`, `s`, `l`, `a` in `0.0..=1.0`).
    pub const fn hsla(h: f32, s: f32, l: f32, a: f32) -> Self {
        Self::Hsla(Hsla { h, s, l, a })
    }

    /// Explicitly parse a CSS color string (`"#2563eb"`, `"steelblue"`, `"rgb(255, 0, 0)"`,
    /// `"currentColor"`, `"none"`).
    ///
    /// Returns `None` if `css` is not a valid CSS color.
    pub fn parse_css(css: &str) -> Option<Self> {
        let trimmed = css.trim();
        if trimmed.eq_ignore_ascii_case("currentcolor") {
            return Some(Self::Current);
        }
        if let Some(var) = trimmed.strip_prefix("var(") {
            let name = var.split([',', ')']).next().unwrap_or_default().trim();
            return Some(
                if name.starts_with("--vp-c-bg") || name == "--plot-background" {
                    Self::Background
                } else {
                    Self::Current
                },
            );
        }
        crate::css::parse(trimmed).map(Self::Hsla)
    }

    /// Return a copy of this color with its alpha multiplied/replaced by `alpha`.
    pub fn with_alpha(self, alpha: f32) -> Self {
        match self {
            Self::Hsla(mut c) => {
                c.a = alpha.clamp(0.0, 1.0);
                Self::Hsla(c)
            }
            other => other,
        }
    }

    /// Convert to an internal [`ColorChannel`].
    pub(crate) fn into_channel(self) -> ColorChannel {
        match self {
            Self::Hsla(c) => ColorChannel::Constant(c),
            Self::Current => ColorChannel::Current,
            Self::Background => ColorChannel::Background,
        }
    }

    /// Convert to an `Hsla` if concrete, or `None` for theme-resolved variants.
    pub fn to_hsla(self) -> Option<Hsla> {
        match self {
            Self::Hsla(c) => Some(c),
            Self::Current | Self::Background => None,
        }
    }

    /// Convert to an `Hsla` usable in `ScaleOptions::colors` (encoding `Current`
    /// with the crate's `CURRENT_COLOR` sentinel).
    pub(crate) fn to_scale_hsla(self) -> Hsla {
        match self {
            Self::Hsla(c) => c,
            Self::Current => crate::css::CURRENT_COLOR,
            Self::Background => Hsla::white(),
        }
    }

    // Named convenience constructors matching common visualization colors.
    pub fn red() -> Self {
        Self::hex(0xff0000)
    }
    pub fn blue() -> Self {
        Self::hex(0x0000ff)
    }
    pub fn green() -> Self {
        Self::hex(0x008000)
    }
    pub fn orange() -> Self {
        Self::hex(0xffa500)
    }
    pub fn purple() -> Self {
        Self::hex(0x800080)
    }
    pub fn gold() -> Self {
        Self::hex(0xffd700)
    }
    pub fn gray() -> Self {
        Self::hex(0x808080)
    }
    pub fn steel_blue() -> Self {
        Self::hex(0x4682b4)
    }
    pub fn crimson() -> Self {
        Self::hex(0xdc143c)
    }
    pub fn teal() -> Self {
        Self::hex(0x008080)
    }
    pub fn indigo() -> Self {
        Self::hex(0x4b0082)
    }
    pub fn coral() -> Self {
        Self::hex(0xff7f50)
    }
    pub fn brown() -> Self {
        Self::hex(0xa52a2a)
    }
    pub fn pink() -> Self {
        Self::hex(0xffc0cb)
    }
    pub fn yellow() -> Self {
        Self::hex(0xffff00)
    }
    pub fn cyan() -> Self {
        Self::hex(0x00ffff)
    }
    pub fn magenta() -> Self {
        Self::hex(0xff00ff)
    }
    pub fn light_gray() -> Self {
        Self::hex(0xd3d3d3)
    }
    pub fn dark_gray() -> Self {
        Self::hex(0xa9a9a9)
    }
    pub fn none() -> Self {
        Self::TRANSPARENT
    }
}

impl From<Hsla> for Color {
    fn from(c: Hsla) -> Self {
        Self::Hsla(c)
    }
}

impl From<Rgba> for Color {
    fn from(c: Rgba) -> Self {
        Self::Hsla(c.into())
    }
}

impl From<nsh_core::Color> for Color {
    fn from(c: nsh_core::Color) -> Self {
        Self::hexa(c.0)
    }
}

/// Built-in categorical, sequential, diverging, and cyclical color schemes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scheme {
    // Categorical
    Observable10,
    Tableau10,
    Category10,
    Accent,
    Dark2,
    Paired,
    Pastel1,
    Pastel2,
    Set1,
    Set2,
    Set3,

    // Sequential (single-hue & multi-hue)
    Blues,
    Greens,
    Greys,
    Purples,
    Reds,
    Oranges,
    Turbo,
    Viridis,
    Magma,
    Inferno,
    Plasma,
    Cividis,
    Cubehelix,
    Warm,
    Cool,
    BuGn,
    BuPu,
    GnBu,
    OrRd,
    PuBuGn,
    PuBu,
    PuRd,
    RdPu,
    YlGnBu,
    YlGn,
    YlOrBr,
    YlOrRd,

    // Diverging
    BrBG,
    PRGn,
    PiYG,
    PuOr,
    RdBu,
    RdGy,
    RdYlBu,
    RdYlGn,
    Spectral,
    /// Reversed `RdBu` (blue to red).
    BuRd,
    /// Reversed `RdYlBu` (blue through yellow to red).
    BuYlRd,

    // Cyclical
    Rainbow,
    Sinebow,
}

impl Scheme {
    /// Canonical scheme name recognized by the scale palette resolver.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Observable10 => "Observable10",
            Self::Tableau10 => "Tableau10",
            Self::Category10 => "Category10",
            Self::Accent => "Accent",
            Self::Dark2 => "Dark2",
            Self::Paired => "Paired",
            Self::Pastel1 => "Pastel1",
            Self::Pastel2 => "Pastel2",
            Self::Set1 => "Set1",
            Self::Set2 => "Set2",
            Self::Set3 => "Set3",
            Self::Blues => "Blues",
            Self::Greens => "Greens",
            Self::Greys => "Greys",
            Self::Purples => "Purples",
            Self::Reds => "Reds",
            Self::Oranges => "Oranges",
            Self::Turbo => "Turbo",
            Self::Viridis => "Viridis",
            Self::Magma => "Magma",
            Self::Inferno => "Inferno",
            Self::Plasma => "Plasma",
            Self::Cividis => "Cividis",
            Self::Cubehelix => "Cubehelix",
            Self::Warm => "Warm",
            Self::Cool => "Cool",
            Self::BuGn => "BuGn",
            Self::BuPu => "BuPu",
            Self::GnBu => "GnBu",
            Self::OrRd => "OrRd",
            Self::PuBuGn => "PuBuGn",
            Self::PuBu => "PuBu",
            Self::PuRd => "PuRd",
            Self::RdPu => "RdPu",
            Self::YlGnBu => "YlGnBu",
            Self::YlGn => "YlGn",
            Self::YlOrBr => "YlOrBr",
            Self::YlOrRd => "YlOrRd",
            Self::BrBG => "BrBG",
            Self::PRGn => "PRGn",
            Self::PiYG => "PiYG",
            Self::PuOr => "PuOr",
            Self::RdBu => "RdBu",
            Self::RdGy => "RdGy",
            Self::RdYlBu => "RdYlBu",
            Self::RdYlGn => "RdYlGn",
            Self::Spectral => "Spectral",
            Self::BuRd => "BuRd",
            Self::BuYlRd => "BuYlRd",
            Self::Rainbow => "Rainbow",
            Self::Sinebow => "Sinebow",
        }
    }

    /// Parse a scheme by name (case-insensitive).
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "observable10" => Self::Observable10,
            "tableau10" => Self::Tableau10,
            "category10" => Self::Category10,
            "accent" => Self::Accent,
            "dark2" => Self::Dark2,
            "paired" => Self::Paired,
            "pastel1" => Self::Pastel1,
            "pastel2" => Self::Pastel2,
            "set1" => Self::Set1,
            "set2" => Self::Set2,
            "set3" => Self::Set3,
            "blues" => Self::Blues,
            "greens" => Self::Greens,
            "greys" | "grays" => Self::Greys,
            "purples" => Self::Purples,
            "reds" => Self::Reds,
            "oranges" => Self::Oranges,
            "turbo" => Self::Turbo,
            "viridis" => Self::Viridis,
            "magma" => Self::Magma,
            "inferno" => Self::Inferno,
            "plasma" => Self::Plasma,
            "cividis" => Self::Cividis,
            "cubehelix" => Self::Cubehelix,
            "warm" => Self::Warm,
            "cool" => Self::Cool,
            "bugn" => Self::BuGn,
            "bupu" => Self::BuPu,
            "gnbu" => Self::GnBu,
            "orrd" => Self::OrRd,
            "pubugn" => Self::PuBuGn,
            "pubu" => Self::PuBu,
            "purd" => Self::PuRd,
            "rdpu" => Self::RdPu,
            "ylgnbu" => Self::YlGnBu,
            "ylgn" => Self::YlGn,
            "ylorbr" => Self::YlOrBr,
            "ylorrd" => Self::YlOrRd,
            "brbg" => Self::BrBG,
            "prgn" => Self::PRGn,
            "piyg" => Self::PiYG,
            "puor" => Self::PuOr,
            "rdbu" => Self::RdBu,
            "rdgy" => Self::RdGy,
            "rdylbu" => Self::RdYlBu,
            "rdylgn" => Self::RdYlGn,
            "spectral" => Self::Spectral,
            "burd" => Self::BuRd,
            "buylrd" => Self::BuYlRd,
            "rainbow" => Self::Rainbow,
            "sinebow" => Self::Sinebow,
            _ => return None,
        })
    }
}

/// Optional per-side edge measurements (margins or insets) in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub top: Option<f32>,
    pub right: Option<f32>,
    pub bottom: Option<f32>,
    pub left: Option<f32>,
}

impl Edges {
    /// Uniform value on all four sides.
    pub const fn all(px: f32) -> Self {
        Self {
            top: Some(px),
            right: Some(px),
            bottom: Some(px),
            left: Some(px),
        }
    }

    /// Explicit values for `(top, right, bottom, left)`.
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top: Some(top),
            right: Some(right),
            bottom: Some(bottom),
            left: Some(left),
        }
    }

    /// Symmetric `(vertical, horizontal)` values.
    pub const fn symmetric(vertical: f32, horizontal: f32) -> Self {
        Self {
            top: Some(vertical),
            right: Some(horizontal),
            bottom: Some(vertical),
            left: Some(horizontal),
        }
    }

    pub const fn top(mut self, px: f32) -> Self {
        self.top = Some(px);
        self
    }

    pub const fn right(mut self, px: f32) -> Self {
        self.right = Some(px);
        self
    }

    pub const fn bottom(mut self, px: f32) -> Self {
        self.bottom = Some(px);
        self
    }

    pub const fn left(mut self, px: f32) -> Self {
        self.left = Some(px);
        self
    }

    pub(crate) const fn to_array(self) -> [Option<f32>; 4] {
        [self.top, self.right, self.bottom, self.left]
    }
}

impl From<f32> for Edges {
    fn from(px: f32) -> Self {
        Self::all(px)
    }
}

/// OpenType font variant for text labels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FontVariant {
    Normal,
    TabularNums,
    LiningNums,
    OldstyleNums,
    SmallCaps,
    Custom(SharedString),
}

impl FontVariant {
    pub(crate) fn into_shared(self) -> SharedString {
        match self {
            Self::Normal => SharedString::new_static("normal"),
            Self::TabularNums => SharedString::new_static("tabular-nums"),
            Self::LiningNums => SharedString::new_static("lining-nums"),
            Self::OldstyleNums => SharedString::new_static("oldstyle-nums"),
            Self::SmallCaps => SharedString::new_static("small-caps"),
            Self::Custom(s) => s,
        }
    }
}
