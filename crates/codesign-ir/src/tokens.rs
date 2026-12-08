use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemeMode {
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::Light
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl RgbaColor {
    pub const fn new(r: u8, g: u8, b: u8, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.trim().strip_prefix('#')?;
        match s.len() {
            6 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                Some(Self { r, g, b, a: 1.0 })
            }
            8 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                let a = u8::from_str_radix(&s[6..8], 16).ok()? as f32 / 255.0;
                Some(Self { r, g, b, a })
            }
            _ => None,
        }
    }

    pub fn to_css_rgba(&self) -> String {
        if (self.a - 1.0).abs() < 0.001 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("rgba({}, {}, {}, {:.3})", self.r, self.g, self.b, self.a)
        }
    }

    pub fn to_hex_opaque(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn to_normalized_rgb(&self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a,
        ]
    }
}

/// Alpha-composites foreground (`fg`) over an opaque or semi-transparent background (`bg`).
pub fn alpha_composite(fg: RgbaColor, bg: RgbaColor) -> RgbaColor {
    let a_fg = fg.a.clamp(0.0, 1.0);
    let a_bg = bg.a.clamp(0.0, 1.0);
    let out_a = a_fg + a_bg * (1.0 - a_fg);
    if out_a <= 1e-5 {
        return RgbaColor::new(0, 0, 0, 0.0);
    }
    let r = ((fg.r as f32 * a_fg + bg.r as f32 * a_bg * (1.0 - a_fg)) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    let g = ((fg.g as f32 * a_fg + bg.g as f32 * a_bg * (1.0 - a_fg)) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    let b = ((fg.b as f32 * a_fg + bg.b as f32 * a_bg * (1.0 - a_fg)) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    RgbaColor::new(r, g, b, out_a)
}

fn linearize_channel(c: u8) -> f64 {
    let s = c as f64 / 255.0;
    if s <= 0.03928 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// Relative luminance per WCAG 2.1.
pub fn relative_luminance(c: RgbaColor) -> f64 {
    0.2126 * linearize_channel(c.r)
        + 0.7152 * linearize_channel(c.g)
        + 0.0722 * linearize_channel(c.b)
}

/// WCAG 2.1 contrast ratio (1.0 ..= 21.0), compositing translucent foreground over background first.
pub fn contrast_ratio(fg: RgbaColor, bg: RgbaColor) -> f64 {
    let effective_fg = if fg.a < 0.999 {
        alpha_composite(fg, bg)
    } else {
        fg
    };
    let l1 = relative_luminance(effective_fg);
    let l2 = relative_luminance(bg);
    let (lighter, darker) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorTokenPair {
    pub key: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub role: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TypographyTokenSpec {
    pub key: &'static str,
    pub font_size: f32,
    pub line_height: f32,
    pub font_weight: u16,
    pub letter_spacing: f32,
    pub hierarchy_rank: u8,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShadowLayerSpec {
    pub dx: f32,
    pub dy: f32,
    pub blur: f32,
    pub spread: f32,
    pub alpha_light: f32,
    pub alpha_dark: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShadowTokenSpec {
    pub key: &'static str,
    pub layers: Vec<ShadowLayerSpec>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlurTokenSpec {
    pub key: &'static str,
    pub radius_px: f32,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EasingTokenSpec {
    pub key: &'static str,
    pub kind: EasingKind,
    pub cubic: [f32; 4],
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EasingKind {
    CubicBezier,
    Spring,
}

pub const COLOR_TOKENS: &[ColorTokenPair] = &[
    ColorTokenPair {
        key: "$color.bg.canvas",
        light: "#F8FAFC",
        dark: "#0B1120",
        role: "background",
    },
    ColorTokenPair {
        key: "$color.surface.card",
        light: "#FFFFFF",
        dark: "#111827",
        role: "surface",
    },
    ColorTokenPair {
        key: "$color.surface.subtle",
        light: "#F1F5F9",
        dark: "#1E293B",
        role: "surface",
    },
    ColorTokenPair {
        key: "$color.surface.elevated",
        light: "#FFFFFF",
        dark: "#1A2333",
        role: "surface",
    },
    ColorTokenPair {
        key: "$color.surface.inverse",
        light: "#0F172A",
        dark: "#F8FAFC",
        role: "surface",
    },
    ColorTokenPair {
        key: "$color.surface.glass",
        light: "#FFFFFFCC",
        dark: "#111827CC",
        role: "surface",
    },
    ColorTokenPair {
        key: "$color.overlay.scrim",
        light: "#0F172A80",
        dark: "#020617B3",
        role: "overlay",
    },
    ColorTokenPair {
        key: "$color.border.default",
        light: "#E2E8F0",
        dark: "#263244",
        role: "border",
    },
    ColorTokenPair {
        key: "$color.border.strong",
        light: "#CBD5E1",
        dark: "#3B4A61",
        role: "border",
    },
    // Text tokens mathematically calibrated for WCAG AA/AAA across Light and Dark surfaces
    ColorTokenPair {
        key: "$color.text.primary",
        light: "#0F172A",
        dark: "#F8FAFC",
        role: "text",
    },
    ColorTokenPair {
        key: "$color.text.secondary",
        light: "#334155",
        dark: "#CBD5E1",
        role: "text",
    },
    ColorTokenPair {
        key: "$color.text.muted",
        light: "#475569",
        dark: "#94A3B8",
        role: "text",
    },
    ColorTokenPair {
        key: "$color.text.onBrand",
        light: "#FFFFFF",
        dark: "#FFFFFF",
        role: "text",
    },
    ColorTokenPair {
        key: "$color.text.inverse",
        light: "#F8FAFC",
        dark: "#0F172A",
        role: "text",
    },
    // Brand tokens (blue accent - contrast >= 4.5 with #FFFFFF on primary)
    ColorTokenPair {
        key: "$color.brand.primary",
        light: "#1D4ED8",
        dark: "#1D4ED8",
        role: "brand",
    },
    ColorTokenPair {
        key: "$color.brand.hover",
        light: "#1E40AF",
        dark: "#2563EB",
        role: "brand",
    },
    ColorTokenPair {
        key: "$color.brand.soft",
        light: "#DBEAFE",
        dark: "#172554",
        role: "brand",
    },
    ColorTokenPair {
        key: "$color.brand.text",
        light: "#1E40AF",
        dark: "#93C5FD",
        role: "text",
    },
    // Semantic status tokens (verified >= 4.5:1 for white on status solid, and statusText on soft/card)
    ColorTokenPair {
        key: "$color.status.success",
        light: "#047857",
        dark: "#047857",
        role: "status",
    },
    ColorTokenPair {
        key: "$color.status.successSoft",
        light: "#D1FAE5",
        dark: "#064E3B",
        role: "status",
    },
    ColorTokenPair {
        key: "$color.status.successText",
        light: "#065F46",
        dark: "#6EE7B7",
        role: "text",
    },
    ColorTokenPair {
        key: "$color.status.warning",
        light: "#B45309",
        dark: "#B45309",
        role: "status",
    },
    ColorTokenPair {
        key: "$color.status.warningSoft",
        light: "#FEF3C7",
        dark: "#451A03",
        role: "status",
    },
    ColorTokenPair {
        key: "$color.status.warningText",
        light: "#92400E",
        dark: "#FCD34D",
        role: "text",
    },
    ColorTokenPair {
        key: "$color.status.danger",
        light: "#B91C1C",
        dark: "#B91C1C",
        role: "status",
    },
    ColorTokenPair {
        key: "$color.status.dangerSoft",
        light: "#FEE2E2",
        dark: "#450A0A",
        role: "status",
    },
    ColorTokenPair {
        key: "$color.status.dangerText",
        light: "#991B1B",
        dark: "#FCA5A5",
        role: "text",
    },
    ColorTokenPair {
        key: "$color.status.info",
        light: "#0369A1",
        dark: "#0369A1",
        role: "status",
    },
    ColorTokenPair {
        key: "$color.status.infoSoft",
        light: "#E0F2FE",
        dark: "#082F49",
        role: "status",
    },
    ColorTokenPair {
        key: "$color.status.infoText",
        light: "#075985",
        dark: "#7DD3FC",
        role: "text",
    },
];

pub const SPACE_TOKENS: &[(&str, f32)] = &[
    ("$space.0", 0.0),
    ("$space.1", 4.0),
    ("$space.2", 8.0),
    ("$space.3", 12.0),
    ("$space.4", 16.0),
    ("$space.5", 20.0),
    ("$space.6", 24.0),
    ("$space.8", 32.0),
    ("$space.10", 40.0),
    ("$space.12", 48.0),
    ("$space.16", 64.0),
];

pub const TYPOGRAPHY_TOKENS: &[TypographyTokenSpec] = &[
    TypographyTokenSpec {
        key: "$type.display.xl",
        font_size: 64.0,
        line_height: 68.0,
        font_weight: 500,
        letter_spacing: -1.3,
        hierarchy_rank: 0,
    },
    TypographyTokenSpec {
        key: "$type.display.lg",
        font_size: 40.0,
        line_height: 48.0,
        font_weight: 700,
        letter_spacing: -0.8,
        hierarchy_rank: 1,
    },
    TypographyTokenSpec {
        key: "$type.heading.lg",
        font_size: 28.0,
        line_height: 36.0,
        font_weight: 700,
        letter_spacing: -0.4,
        hierarchy_rank: 2,
    },
    TypographyTokenSpec {
        key: "$type.heading.md",
        font_size: 22.0,
        line_height: 30.0,
        font_weight: 600,
        letter_spacing: -0.2,
        hierarchy_rank: 3,
    },
    TypographyTokenSpec {
        key: "$type.heading.sm",
        font_size: 17.0,
        line_height: 24.0,
        font_weight: 600,
        letter_spacing: -0.1,
        hierarchy_rank: 4,
    },
    TypographyTokenSpec {
        key: "$type.body.lg",
        font_size: 16.0,
        line_height: 24.0,
        font_weight: 400,
        letter_spacing: 0.0,
        hierarchy_rank: 5,
    },
    TypographyTokenSpec {
        key: "$type.body.md",
        font_size: 14.0,
        line_height: 20.0,
        font_weight: 400,
        letter_spacing: 0.0,
        hierarchy_rank: 6,
    },
    TypographyTokenSpec {
        key: "$type.caption",
        font_size: 12.0,
        line_height: 16.0,
        font_weight: 500,
        letter_spacing: 0.1,
        hierarchy_rank: 7,
    },
];

pub const RADIUS_TOKENS: &[(&str, f32)] = &[
    ("$radius.none", 0.0),
    ("$radius.sm", 6.0),
    ("$radius.md", 10.0),
    ("$radius.lg", 16.0),
    ("$radius.xl", 24.0),
    ("$radius.full", 9999.0),
];

pub fn shadow_token_specs() -> Vec<ShadowTokenSpec> {
    vec![
        ShadowTokenSpec {
            key: "$shadow.none",
            layers: vec![],
        },
        ShadowTokenSpec {
            key: "$shadow.sm",
            layers: vec![
                ShadowLayerSpec {
                    dx: 0.0,
                    dy: 1.0,
                    blur: 2.0,
                    spread: 0.0,
                    alpha_light: 0.06,
                    alpha_dark: 0.25,
                },
                ShadowLayerSpec {
                    dx: 0.0,
                    dy: 1.0,
                    blur: 3.0,
                    spread: 0.0,
                    alpha_light: 0.08,
                    alpha_dark: 0.30,
                },
            ],
        },
        ShadowTokenSpec {
            key: "$shadow.md",
            layers: vec![
                ShadowLayerSpec {
                    dx: 0.0,
                    dy: 4.0,
                    blur: 8.0,
                    spread: -2.0,
                    alpha_light: 0.08,
                    alpha_dark: 0.32,
                },
                ShadowLayerSpec {
                    dx: 0.0,
                    dy: 2.0,
                    blur: 4.0,
                    spread: -1.0,
                    alpha_light: 0.05,
                    alpha_dark: 0.22,
                },
            ],
        },
        ShadowTokenSpec {
            key: "$shadow.lg",
            layers: vec![
                ShadowLayerSpec {
                    dx: 0.0,
                    dy: 12.0,
                    blur: 24.0,
                    spread: -4.0,
                    alpha_light: 0.12,
                    alpha_dark: 0.45,
                },
                ShadowLayerSpec {
                    dx: 0.0,
                    dy: 4.0,
                    blur: 10.0,
                    spread: -2.0,
                    alpha_light: 0.06,
                    alpha_dark: 0.28,
                },
            ],
        },
        ShadowTokenSpec {
            key: "$shadow.tactile",
            layers: vec![
                ShadowLayerSpec {
                    dx: 0.0,
                    dy: 14.0,
                    blur: 24.0,
                    spread: -4.0,
                    alpha_light: 0.16,
                    alpha_dark: 0.48,
                },
                ShadowLayerSpec {
                    dx: 0.0,
                    dy: 3.0,
                    blur: 4.0,
                    spread: 0.0,
                    alpha_light: 0.14,
                    alpha_dark: 0.35,
                },
            ],
        },
    ]
}

pub const BLUR_TOKENS: &[BlurTokenSpec] = &[
    BlurTokenSpec {
        key: "$blur.none",
        radius_px: 0.0,
    },
    BlurTokenSpec {
        key: "$blur.glass.sm",
        radius_px: 8.0,
    },
    BlurTokenSpec {
        key: "$blur.glass.md",
        radius_px: 16.0,
    },
    BlurTokenSpec {
        key: "$blur.glass.lg",
        radius_px: 24.0,
    },
];

pub const DURATION_TOKENS: &[(&str, u32)] = &[
    ("$duration.instant", 90),
    ("$duration.fast", 180),
    ("$duration.normal", 300),
    ("$duration.slow", 520),
    ("$duration.ambient", 1800),
];

pub const STAGGER_TOKENS: &[(&str, u32)] = &[
    ("$stagger.tight", 40),
    ("$stagger.normal", 80),
    ("$stagger.relaxed", 140),
];

pub const EASING_TOKENS: &[EasingTokenSpec] = &[
    EasingTokenSpec {
        key: "$easing.standard",
        kind: EasingKind::CubicBezier,
        cubic: [0.2, 0.0, 0.0, 1.0],
        stiffness: 0.0,
        damping: 0.0,
        mass: 1.0,
    },
    EasingTokenSpec {
        key: "$easing.enter",
        kind: EasingKind::CubicBezier,
        cubic: [0.05, 0.7, 0.1, 1.0],
        stiffness: 0.0,
        damping: 0.0,
        mass: 1.0,
    },
    EasingTokenSpec {
        key: "$easing.exit",
        kind: EasingKind::CubicBezier,
        cubic: [0.3, 0.0, 0.8, 0.15],
        stiffness: 0.0,
        damping: 0.0,
        mass: 1.0,
    },
    EasingTokenSpec {
        key: "$easing.spring.snappy",
        kind: EasingKind::Spring,
        cubic: [0.2, 0.9, 0.3, 1.0],
        stiffness: 380.0,
        damping: 28.0,
        mass: 1.0,
    },
    EasingTokenSpec {
        key: "$easing.spring.gentle",
        kind: EasingKind::Spring,
        cubic: [0.22, 1.0, 0.36, 1.0],
        stiffness: 210.0,
        damping: 22.0,
        mass: 1.0,
    },
];

pub fn resolve_color_token(key: &str, theme: ThemeMode) -> Option<RgbaColor> {
    COLOR_TOKENS.iter().find(|c| c.key == key).and_then(|pair| {
        let hex = match theme {
            ThemeMode::Light => pair.light,
            ThemeMode::Dark => pair.dark,
        };
        RgbaColor::from_hex(hex)
    })
}

pub fn resolve_color_with_overrides(
    key: &str,
    theme: ThemeMode,
    overrides: &BTreeMap<String, String>,
) -> Option<RgbaColor> {
    if let Some(hex) = overrides.get(key) {
        if let Some(c) = RgbaColor::from_hex(hex) {
            return Some(c);
        }
    }
    resolve_color_token(key, theme)
}

pub fn is_valid_color_token(key: &str) -> bool {
    COLOR_TOKENS.iter().any(|c| c.key == key)
}

pub fn is_valid_text_color_token(key: &str) -> bool {
    COLOR_TOKENS
        .iter()
        .any(|c| c.key == key && c.role == "text")
}

pub fn all_color_token_keys() -> Vec<&'static str> {
    COLOR_TOKENS.iter().map(|c| c.key).collect()
}

pub fn text_color_token_keys() -> Vec<&'static str> {
    COLOR_TOKENS
        .iter()
        .filter(|c| c.role == "text")
        .map(|c| c.key)
        .collect()
}

pub fn resolve_space_token(key: &str) -> Option<f32> {
    SPACE_TOKENS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
}

pub fn all_space_token_keys() -> Vec<&'static str> {
    SPACE_TOKENS.iter().map(|(k, _)| *k).collect()
}

pub fn snap_px_to_space_token(px: f32) -> &'static str {
    SPACE_TOKENS
        .iter()
        .min_by(|a, b| {
            (a.1 - px)
                .abs()
                .partial_cmp(&(b.1 - px).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(k, _)| *k)
        .unwrap_or("$space.4")
}

pub fn resolve_typography_token(key: &str) -> Option<&'static TypographyTokenSpec> {
    TYPOGRAPHY_TOKENS.iter().find(|t| t.key == key)
}

pub fn all_typography_token_keys() -> Vec<&'static str> {
    TYPOGRAPHY_TOKENS.iter().map(|t| t.key).collect()
}

pub fn resolve_radius_token(key: &str) -> Option<f32> {
    RADIUS_TOKENS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
}

pub fn all_radius_token_keys() -> Vec<&'static str> {
    RADIUS_TOKENS.iter().map(|(k, _)| *k).collect()
}

pub fn resolve_shadow_token(key: &str) -> Option<ShadowTokenSpec> {
    shadow_token_specs().into_iter().find(|s| s.key == key)
}

pub fn all_shadow_token_keys() -> Vec<&'static str> {
    vec!["$shadow.none", "$shadow.sm", "$shadow.md", "$shadow.lg", "$shadow.tactile"]
}

pub fn resolve_blur_token(key: &str) -> Option<f32> {
    BLUR_TOKENS
        .iter()
        .find(|b| b.key == key)
        .map(|b| b.radius_px)
}

pub fn all_blur_token_keys() -> Vec<&'static str> {
    BLUR_TOKENS.iter().map(|b| b.key).collect()
}

pub fn resolve_duration_token(key: &str) -> Option<u32> {
    DURATION_TOKENS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
}

pub fn all_duration_token_keys() -> Vec<&'static str> {
    DURATION_TOKENS.iter().map(|(k, _)| *k).collect()
}

pub fn resolve_stagger_token(key: &str) -> Option<u32> {
    STAGGER_TOKENS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
}

pub fn all_stagger_token_keys() -> Vec<&'static str> {
    STAGGER_TOKENS.iter().map(|(k, _)| *k).collect()
}

pub fn resolve_easing_token(key: &str) -> Option<&'static EasingTokenSpec> {
    EASING_TOKENS.iter().find(|e| e.key == key)
}

pub fn all_easing_token_keys() -> Vec<&'static str> {
    EASING_TOKENS.iter().map(|e| e.key).collect()
}

pub fn token_palette_map(theme: ThemeMode) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for pair in COLOR_TOKENS {
        let val = match theme {
            ThemeMode::Light => pair.light,
            ThemeMode::Dark => pair.dark,
        };
        map.insert(pair.key.to_string(), val.to_string());
    }
    map
}
