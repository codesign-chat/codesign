use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractedDesignSystem {
    pub source_name: String,
    pub theme_mode: String, // "light" | "dark"
    pub primary_font: String,
    pub body_bg: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub brand_primary: String,
    pub brand_presets: Vec<String>,
    pub neutral_scale: BTreeMap<String, String>,
    pub type_scale: Vec<(String, String)>,
    pub button_radius: String,
}

pub fn extract_aigocy_or_css(path_or_url: &str) -> Option<ExtractedDesignSystem> {
    // 1. Direct directory containing assets/css/styles.css
    let candidate_dir = Path::new(path_or_url);
    if candidate_dir.is_dir() {
        let css_path = candidate_dir.join("assets/css/styles.css");
        if let Ok(css) = std::fs::read_to_string(&css_path) {
            return Some(parse_css_design_system(path_or_url, &css));
        }
    }

    // 2. Zip archive (e.g. /home/antigravity/aigocy_assets.zip)
    let zip_candidates = [
        path_or_url,
        "/home/antigravity/aigocy_assets.zip",
    ];
    for zp in zip_candidates {
        let p = Path::new(zp);
        if p.is_file() && zp.ends_with(".zip") {
            if let Ok(out) = Command::new("unzip")
                .args(["-p", zp, "assets/css/styles.css"])
                .output()
            {
                if out.status.success() && !out.stdout.is_empty() {
                    let css = String::from_utf8_lossy(&out.stdout);
                    return Some(parse_css_design_system(zp, &css));
                }
            }
        }
    }

    None
}

pub fn parse_css_design_system(source_name: &str, css: &str) -> ExtractedDesignSystem {
    let mut vars: BTreeMap<String, String> = BTreeMap::new();
    let mut brand_presets: Vec<String> = Vec::new();
    let mut neutral_scale: BTreeMap<String, String> = BTreeMap::new();

    // Parse :root { --key: value; }
    if let Some(root_start) = css.find(":root {") {
        if let Some(root_end) = css[root_start..].find('}') {
            let block = &css[root_start..root_start + root_end];
            for line in block.lines() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("--") {
                    if let Some((k, v)) = rest.split_once(':') {
                        let key = k.trim().to_string();
                        let val = v.trim().trim_end_matches(';').trim().to_string();
                        if key.starts_with("neutral-") {
                            neutral_scale.insert(key.clone(), val.clone());
                        }
                        vars.insert(key, val);
                    }
                }
            }
        }
    }

    // Parse [data-color-primary=...] presets
    for chunk in css.split("[data-color-primary=") {
        if let Some(end) = chunk.find('}') {
            let block = &chunk[..end];
            if let Some(b_idx) = block.find("--brand:") {
                let after = &block[b_idx + "--brand:".len()..];
                if let Some(semi) = after.find(';') {
                    let hex = after[..semi].trim().to_string();
                    if !brand_presets.contains(&hex) {
                        brand_presets.push(hex);
                    }
                }
            }
        }
    }

    let body_bg = vars
        .get("body")
        .cloned()
        .unwrap_or_else(|| "#EDECEC".to_string());
    let text_primary = vars
        .get("primary")
        .cloned()
        .unwrap_or_else(|| "#09090B".to_string());
    let text_secondary = vars
        .get("secondary")
        .cloned()
        .unwrap_or_else(|| "#71717A".to_string());
    let brand_primary = vars
        .get("brand")
        .cloned()
        .unwrap_or_else(|| "#FD3A25".to_string());

    // Detect primary font from body { font-family: ... }
    let primary_font = if css.contains("\"Urbanist\"") {
        "Urbanist, sans-serif".to_string()
    } else if css.contains("\"Inter\"") {
        "Inter, sans-serif".to_string()
    } else {
        "System Sans".to_string()
    };

    // Determine light vs dark from body_bg luminance
    let theme_mode = if is_light_hex(&body_bg) {
        "light".to_string()
    } else {
        "dark".to_string()
    };

    let type_scale = vec![
        ("h1 / Display".to_string(), "64px / 64px (400)".to_string()),
        ("h2 / Section".to_string(), "48px / 60px (400)".to_string()),
        ("h3 / Subhead".to_string(), "40px / 52px (400)".to_string()),
        ("h4 / Card".to_string(), "36px / 48px (400)".to_string()),
        ("body".to_string(), "16px / 24px (400)".to_string()),
    ];

    let button_radius = if css.contains("border-radius: 99px") {
        "99px (Pill)".to_string()
    } else {
        "8px".to_string()
    };

    ExtractedDesignSystem {
        source_name: source_name.to_string(),
        theme_mode,
        primary_font,
        body_bg,
        text_primary,
        text_secondary,
        brand_primary,
        brand_presets,
        neutral_scale,
        type_scale,
        button_radius,
    }
}

fn is_light_hex(hex: &str) -> bool {
    let h = hex.trim().trim_start_matches('#');
    if h.len() < 6 {
        return true;
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(240) as f32;
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(240) as f32;
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(240) as f32;
    (0.2126 * r + 0.7152 * g + 0.0722 * b) > 128.0
}
