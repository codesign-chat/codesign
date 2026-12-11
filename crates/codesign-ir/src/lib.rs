pub mod components;
pub mod icons;
pub mod motion;
pub mod patch;
pub mod registry;
pub mod schema;
pub mod tokens;
pub mod vectors;

pub use components::*;
pub use icons::*;
pub use motion::*;
pub use patch::*;
pub use registry::*;
pub use schema::*;
pub use tokens::*;
pub use vectors::*;

use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignSystemResponse {
    pub tokens: BTreeMap<String, serde_json::Value>,
    pub breakpoints: BTreeMap<&'static str, f32>,
    pub component_summaries: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub component_details: Vec<ComponentDetail>,
    pub icons: serde_json::Value,
    pub vector_rigs: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentDetail {
    pub spec: ComponentSpec,
    pub example_props: serde_json::Value,
}

/// Two-tier on-demand Design System loader (Tier 1 < 700 tokens; Tier 2 expands `component_names`).
pub fn get_design_system(
    token_categories: Option<&[String]>,
    component_names: Option<&[String]>,
) -> DesignSystemResponse {
    get_design_system_with_packs(token_categories, component_names, None)
}

pub fn get_design_system_with_packs(
    token_categories: Option<&[String]>,
    component_names: Option<&[String]>,
    packs: Option<&[String]>,
) -> DesignSystemResponse {
    let explicit_filter = token_categories.map(|l| !l.is_empty()).unwrap_or(false);
    let want = |cat: &str| -> bool {
        match token_categories {
            None => true,
            Some(list) if list.is_empty() => true,
            Some(list) => list.iter().any(|c| c.eq_ignore_ascii_case(cat)),
        }
    };

    let mut tokens = BTreeMap::new();
    if want("color") {
        if explicit_filter {
            tokens.insert("color".to_string(), serde_json::json!(all_color_token_keys()));
        } else {
            tokens.insert(
                "color".to_string(),
                serde_json::json!(
                    "$color.{bg.canvas,surface.{card,subtle,elevated,inverse,glass},overlay.scrim,border.{default,strong},text.{primary,secondary,muted,onBrand,inverse},brand.{primary,hover,soft,text},status.{success,warning,danger,info}[Soft|Text]}"
                ),
            );
        }
    }
    if want("space") {
        if explicit_filter {
            let map: BTreeMap<_, _> = SPACE_TOKENS.iter().copied().collect();
            tokens.insert("space".to_string(), serde_json::json!(map));
        } else {
            tokens.insert(
                "space".to_string(),
                serde_json::json!("$space.{0:0,1:4,2:8,3:12,4:16,5:20,6:24,8:32,10:40,12:48,16:64}"),
            );
        }
    }
    if want("typography") {
        tokens.insert(
            "typography".to_string(),
            serde_json::json!("$type.{display.lg:40,heading.lg:28,heading.md:22,heading.sm:17,body.lg:16,body.md:14,caption:12}"),
        );
    }
    if want("radius") {
        tokens.insert("radius".to_string(), serde_json::json!("$radius.{none,sm,md,lg,full}"));
    }
    if want("shadow") {
        tokens.insert("shadow".to_string(), serde_json::json!("$shadow.{none,sm,md,lg}"));
    }
    if want("blur") {
        tokens.insert("blur".to_string(), serde_json::json!("$blur.{none,glass.sm,glass.md,glass.lg}"));
    }
    if want("motion") {
        tokens.insert(
            "motion".to_string(),
            serde_json::json!({
                "duration": "$duration.{instant,fast,normal,slow,ambient}",
                "easing": "$easing.{standard,enter,exit,spring.snappy,spring.gentle}",
                "stagger": "$stagger.{tight,normal,relaxed}"
            }),
        );
    }

    let mut breakpoints = BTreeMap::new();
    breakpoints.insert("mobile", 390.0);
    breakpoints.insert("tablet", 768.0);
    breakpoints.insert("desktop", 1440.0);

    let parsed_packs: Option<Vec<ComponentPack>> = packs.map(|list| {
        list.iter()
            .filter_map(|p| ComponentPack::from_str_opt(p))
            .collect::<Vec<_>>()
    });
    // Scope the registry read guard tightly: the RwLock is writer-preferring, so
    // holding a guard across a nested registry read deadlocks against a queued
    // writer (see `global_registry`).
    let (component_summaries, component_details) = {
        let reg = global_registry().read().unwrap();
        let summaries = reg.get_compact_summaries(parsed_packs.as_deref());
        let details = match component_names {
            Some(names) if !names.is_empty() => reg.get_detailed_specs(names, true),
            _ => Vec::new(),
        };
        (summaries, details)
    };

    let icons = if explicit_filter && want("icons") {
        serde_json::json!(all_icon_keys())
    } else {
        let suffixes: Vec<&str> = all_icon_keys()
            .into_iter()
            .map(|k| k.strip_prefix("$icon.").unwrap_or(k))
            .collect();
        serde_json::json!(format!("$icon.{{{}}}", suffixes.join(",")))
    };

    DesignSystemResponse {
        tokens,
        breakpoints,
        component_summaries,
        component_details,
        icons,
        vector_rigs: all_vector_rig_keys(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strict_schema_rejects_unknown_fields() {
        let json = r#"{
            "id": "n1",
            "name": "Text1",
            "unknownMagicField": 123,
            "kind": {
                "type": "Text",
                "content": "Hello",
                "typographyToken": "$type.body.md",
                "colorToken": "$color.text.primary"
            }
        }"#;
        let parsed: Result<DesignNode, _> = serde_json::from_str(json);
        assert!(parsed.is_err(), "deny_unknown_fields must reject unknown fields");
    }

    #[test]
    fn test_levenshtein_candidates_for_mistyped_tokens() {
        let keys = all_color_token_keys();
        let cands = suggest_candidates("$color.bg.white", &keys);
        assert!(
            cands.contains(&"$color.bg.canvas".to_string()),
            "expected $color.bg.canvas in {:?}",
            cands
        );

        let comps = all_component_names();
        let comp_cands = suggest_candidates("DataTabel", &comps);
        assert_eq!(comp_cands.first().map(|s| s.as_str()), Some("DataTable"));
    }

    #[test]
    fn test_tier1_design_system_is_compact() {
        let ds = get_design_system(None, None);
        assert!(ds.component_details.is_empty());
        assert_eq!(ds.component_summaries.len(), 15);
        assert_eq!(ds.vector_rigs.len(), 5);
        let serialized = serde_json::to_string(&ds).unwrap();
        // Spec requirement: total Tier-1 overhead < 700 Tokens (~2800 chars)
        assert!(serialized.len() < 2600, "Tier 1 payload too large: {} bytes", serialized.len());

        let tier2 = get_design_system(None, Some(&["DataTable".to_string()]));
        assert_eq!(tier2.component_details.len(), 1);
    }

    #[test]
    fn test_default_tokens_meet_wcag_aa_in_both_themes() {
        for theme in [ThemeMode::Light, ThemeMode::Dark] {
            let canvas = resolve_color_token("$color.bg.canvas", theme).unwrap();
            let card = resolve_color_token("$color.surface.card", theme).unwrap();
            let primary = resolve_color_token("$color.text.primary", theme).unwrap();
            let secondary = resolve_color_token("$color.text.secondary", theme).unwrap();
            let muted = resolve_color_token("$color.text.muted", theme).unwrap();

            assert!(contrast_ratio(primary, canvas) >= 6.5);
            assert!(contrast_ratio(primary, card) >= 6.5);
            assert!(contrast_ratio(secondary, card) >= 6.5);
            assert!(contrast_ratio(muted, canvas) >= 4.6);
            assert!(contrast_ratio(muted, card) >= 4.6);

            let on_brand = resolve_color_token("$color.text.onBrand", theme).unwrap();
            let brand = resolve_color_token("$color.brand.primary", theme).unwrap();
            assert!(contrast_ratio(on_brand, brand) >= 4.5);
        }
    }

    #[test]
    fn test_menu_close_morph_states_have_aligned_skeletons() {
        let rig = resolve_vector_rig("$vector.menu-close").unwrap();
        let menu = &rig.morph_states[0];
        let close = &rig.morph_states[1];
        assert_eq!(menu.part_paths.len(), close.part_paths.len());
        for ((p1, d1), (p2, d2)) in menu.part_paths.iter().zip(close.part_paths.iter()) {
            assert_eq!(p1, p2);
            let cmds1: Vec<&str> = d1.split_whitespace().filter(|t| t.len() == 1 && t.chars().all(|c| c.is_ascii_alphabetic())).collect();
            let cmds2: Vec<&str> = d2.split_whitespace().filter(|t| t.len() == 1 && t.chars().all(|c| c.is_ascii_alphabetic())).collect();
            assert_eq!(cmds1, cmds2);
        }
    }
}
