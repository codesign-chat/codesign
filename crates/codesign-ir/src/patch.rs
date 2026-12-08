use crate::components::{all_component_names, resolve_component, PropKind};
use crate::icons::{all_icon_keys, is_valid_icon_size, resolve_icon};
use crate::motion::{ChoreographyTrack, NodeInteraction, VectorRigAnimation};
use crate::schema::{DesignDocument, DesignNode, NodeKind};
use crate::tokens::{
    all_blur_token_keys, all_color_token_keys, all_duration_token_keys, all_easing_token_keys,
    all_radius_token_keys, all_shadow_token_keys, all_space_token_keys, all_stagger_token_keys,
    all_typography_token_keys, is_valid_color_token, resolve_blur_token, resolve_duration_token,
    resolve_easing_token, resolve_radius_token, resolve_shadow_token, resolve_space_token,
    resolve_stagger_token, resolve_typography_token, ThemeMode,
};
use crate::vectors::{all_vector_rig_keys, resolve_vector_rig, vector_morph_state_path, vector_part_exists};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use strsim::levenshtein;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum PatchOp {
    AddNode {
        parent_id: String,
        #[serde(default)]
        slot: Option<String>,
        #[serde(default)]
        index: Option<usize>,
        node: DesignNode,
    },
    UpdateNode {
        node_id: String,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        semantic_role: Option<crate::schema::SemanticRole>,
        #[serde(default)]
        shared_id: Option<Option<String>>,
        #[serde(default)]
        layout: Option<crate::schema::LayoutStyle>,
        #[serde(default)]
        surface: Option<crate::schema::SurfaceStyle>,
        #[serde(default)]
        interaction: Option<Option<NodeInteraction>>,
        #[serde(default)]
        kind: Option<NodeKind>,
    },
    RemoveNode {
        node_id: String,
    },
    MoveNode {
        node_id: String,
        new_parent_id: String,
        #[serde(default)]
        new_slot: Option<String>,
        #[serde(default)]
        index: Option<usize>,
    },
    SetSlot {
        component_node_id: String,
        slot: String,
        child_ids: Vec<String>,
    },
    SetLock {
        node_id: String,
        locked: bool,
    },
    UpdateMotion {
        #[serde(default)]
        choreography_tracks: Option<Vec<ChoreographyTrack>>,
        #[serde(default)]
        vector_animations: Option<Vec<VectorRigAnimation>>,
    },
    UpdateTheme {
        theme: ThemeMode,
    },
    SetTokenOverrides {
        overrides: BTreeMap<String, String>,
    },
}

impl PatchOp {
    pub fn target_node_id(&self) -> Option<&str> {
        match self {
            PatchOp::AddNode { parent_id, .. } => Some(parent_id.as_str()),
            PatchOp::UpdateNode { node_id, .. } => Some(node_id.as_str()),
            PatchOp::RemoveNode { node_id } => Some(node_id.as_str()),
            PatchOp::MoveNode { node_id, .. } => Some(node_id.as_str()),
            PatchOp::SetSlot { component_node_id, .. } => Some(component_node_id.as_str()),
            PatchOp::SetLock { node_id, .. } => Some(node_id.as_str()),
            PatchOp::UpdateMotion { .. }
            | PatchOp::UpdateTheme { .. }
            | PatchOp::SetTokenOverrides { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatchRequest {
    pub base_revision: u64,
    pub summary: String,
    #[serde(default)]
    pub dry_run: bool,
    pub ops: Vec<PatchOp>,
    #[serde(default)]
    pub approved_locked_node_ids: Vec<String>,
    #[serde(default = "default_true")]
    pub auto_relock: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationIssue {
    pub path: String,
    pub message: String,
    pub invalid_value: String,
    pub valid_candidates: Vec<String>,
}

/// Computes top-3 Levenshtein + prefix-aware candidates (e.g. `$color.bg.white` -> `$color.bg.canvas`).
pub fn suggest_candidates(invalid: &str, allowed: &[&str]) -> Vec<String> {
    let needle = invalid.to_lowercase();
    let needle_parts: Vec<&str> = needle.split('.').collect();
    let mut scored: Vec<(i32, usize, &str)> = allowed
        .iter()
        .map(|&cand| {
            let cand_lower = cand.to_lowercase();
            let dist = levenshtein(&needle, &cand_lower) as i32;
            let mut bonus = 0i32;
            let cand_parts: Vec<&str> = cand_lower.split('.').collect();
            for (i, np) in needle_parts.iter().enumerate() {
                if let Some(cp) = cand_parts.get(i) {
                    if np == cp {
                        bonus += 4;
                    } else if cp.starts_with(np) || np.starts_with(cp) {
                        bonus += 2;
                    }
                }
            }
            if needle.contains("white") && cand_lower.contains("canvas") {
                bonus += 6;
            }
            if needle.contains("black") && cand_lower.contains("primary") {
                bonus += 4;
            }
            (dist - bonus, dist as usize, cand)
        })
        .collect();
    scored.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(b.2)));
    scored.into_iter().take(3).map(|(_, _, c)| c.to_string()).collect()
}

pub fn validate_node_semantics(doc: &DesignDocument, node: &DesignNode, issues: &mut Vec<ValidationIssue>) {
    let base = format!("nodes.{}", node.id);

    // Validate layout tokens
    if resolve_space_token(&node.layout.gap_token).is_none() {
        let allowed = all_space_token_keys();
        issues.push(ValidationIssue {
            path: format!("{base}.layout.gapToken"),
            message: format!("Unknown spacing token '{}'", node.layout.gap_token),
            invalid_value: node.layout.gap_token.clone(),
            valid_candidates: suggest_candidates(&node.layout.gap_token, &allowed),
        });
    }
    for (edge, tok) in [
        ("top", &node.layout.padding.top),
        ("right", &node.layout.padding.right),
        ("bottom", &node.layout.padding.bottom),
        ("left", &node.layout.padding.left),
    ] {
        if resolve_space_token(tok).is_none() {
            let allowed = all_space_token_keys();
            issues.push(ValidationIssue {
                path: format!("{base}.layout.padding.{edge}"),
                message: format!("Unknown padding token '{tok}'"),
                invalid_value: tok.clone(),
                valid_candidates: suggest_candidates(tok, &allowed),
            });
        }
    }
    if let Some(ov) = &node.layout.overlay {
        if resolve_space_token(&ov.offset_x_token).is_none() {
            let allowed = all_space_token_keys();
            issues.push(ValidationIssue {
                path: format!("{base}.layout.overlay.offsetXToken"),
                message: format!("Unknown overlay offsetXToken '{}'", ov.offset_x_token),
                invalid_value: ov.offset_x_token.clone(),
                valid_candidates: suggest_candidates(&ov.offset_x_token, &allowed),
            });
        }
        if resolve_space_token(&ov.offset_y_token).is_none() {
            let allowed = all_space_token_keys();
            issues.push(ValidationIssue {
                path: format!("{base}.layout.overlay.offsetYToken"),
                message: format!("Unknown overlay offsetYToken '{}'", ov.offset_y_token),
                invalid_value: ov.offset_y_token.clone(),
                valid_candidates: suggest_candidates(&ov.offset_y_token, &allowed),
            });
        }
    }

    // Validate surface tokens
    let color_keys = all_color_token_keys();
    if let Some(bg) = &node.surface.background_token {
        if !is_valid_color_token(bg) {
            issues.push(ValidationIssue {
                path: format!("{base}.surface.backgroundToken"),
                message: format!("Unknown color token '{bg}'"),
                invalid_value: bg.clone(),
                valid_candidates: suggest_candidates(bg, &color_keys),
            });
        }
    }
    if let Some(border) = &node.surface.border_token {
        if !is_valid_color_token(border) {
            issues.push(ValidationIssue {
                path: format!("{base}.surface.borderToken"),
                message: format!("Unknown color token '{border}'"),
                invalid_value: border.clone(),
                valid_candidates: suggest_candidates(border, &color_keys),
            });
        }
    }
    if let Some(rad) = &node.surface.radius_token {
        if resolve_radius_token(rad).is_none() {
            let allowed = all_radius_token_keys();
            issues.push(ValidationIssue {
                path: format!("{base}.surface.radiusToken"),
                message: format!("Unknown radius token '{rad}'"),
                invalid_value: rad.clone(),
                valid_candidates: suggest_candidates(rad, &allowed),
            });
        }
    }
    if let Some(sh) = &node.surface.shadow_token {
        if resolve_shadow_token(sh).is_none() {
            let allowed = all_shadow_token_keys();
            issues.push(ValidationIssue {
                path: format!("{base}.surface.shadowToken"),
                message: format!("Unknown shadow token '{sh}'"),
                invalid_value: sh.clone(),
                valid_candidates: suggest_candidates(sh, &allowed),
            });
        }
    }
    if let Some(bl) = &node.surface.blur_token {
        if resolve_blur_token(bl).is_none() {
            let allowed = all_blur_token_keys();
            issues.push(ValidationIssue {
                path: format!("{base}.surface.blurToken"),
                message: format!("Unknown blur token '{bl}'"),
                invalid_value: bl.clone(),
                valid_candidates: suggest_candidates(bl, &allowed),
            });
        }
    }

    // Validate interaction tokens
    if let Some(inter) = &node.interaction {
        if resolve_duration_token(&inter.transition.duration_token).is_none() {
            let allowed = all_duration_token_keys();
            issues.push(ValidationIssue {
                path: format!("{base}.interaction.transition.durationToken"),
                message: format!("Unknown duration token '{}'", inter.transition.duration_token),
                invalid_value: inter.transition.duration_token.clone(),
                valid_candidates: suggest_candidates(&inter.transition.duration_token, &allowed),
            });
        }
        if resolve_easing_token(&inter.transition.easing_token).is_none() {
            let allowed = all_easing_token_keys();
            issues.push(ValidationIssue {
                path: format!("{base}.interaction.transition.easingToken"),
                message: format!("Unknown easing token '{}'", inter.transition.easing_token),
                invalid_value: inter.transition.easing_token.clone(),
                valid_candidates: suggest_candidates(&inter.transition.easing_token, &allowed),
            });
        }
        for (state, ov) in &inter.states {
            for (field, tok) in [
                ("backgroundToken", &ov.background_token),
                ("borderToken", &ov.border_token),
                ("textColorToken", &ov.text_color_token),
            ] {
                if let Some(t) = tok {
                    if !is_valid_color_token(t) {
                        issues.push(ValidationIssue {
                            path: format!("{base}.interaction.states.{state:?}.{field}"),
                            message: format!("Unknown color token '{t}'"),
                            invalid_value: t.clone(),
                            valid_candidates: suggest_candidates(t, &color_keys),
                        });
                    }
                }
            }
            if let Some(sh) = &ov.shadow_token {
                if resolve_shadow_token(sh).is_none() {
                    let allowed = all_shadow_token_keys();
                    issues.push(ValidationIssue {
                        path: format!("{base}.interaction.states.{state:?}.shadowToken"),
                        message: format!("Unknown shadow token '{sh}'"),
                        invalid_value: sh.clone(),
                        valid_candidates: suggest_candidates(sh, &allowed),
                    });
                }
            }
        }
    }

    // Kind-specific validation
    match &node.kind {
        NodeKind::Screen { children, width, .. } => {
            if (*width - 390.0).abs() > 0.5 && (*width - 768.0).abs() > 0.5 && (*width - 1440.0).abs() > 0.5 {
                issues.push(ValidationIssue {
                    path: format!("{base}.width"),
                    message: format!("Screen width {width} must match mobile (390), tablet (768), or desktop (1440)"),
                    invalid_value: width.to_string(),
                    valid_candidates: vec!["390".into(), "768".into(), "1440".into()],
                });
            }
            for cid in children {
                if !doc.nodes.contains_key(cid) {
                    issues.push(ValidationIssue {
                        path: format!("{base}.children"),
                        message: format!("Child node '{cid}' does not exist"),
                        invalid_value: cid.clone(),
                        valid_candidates: vec![],
                    });
                }
            }
        }
        NodeKind::Container { children } => {
            for cid in children {
                if !doc.nodes.contains_key(cid) {
                    issues.push(ValidationIssue {
                        path: format!("{base}.children"),
                        message: format!("Child node '{cid}' does not exist"),
                        invalid_value: cid.clone(),
                        valid_candidates: vec![],
                    });
                }
            }
        }
        NodeKind::Text {
            typography_token,
            color_token,
            ..
        } => {
            if resolve_typography_token(typography_token).is_none() {
                let allowed = all_typography_token_keys();
                issues.push(ValidationIssue {
                    path: format!("{base}.typographyToken"),
                    message: format!("Unknown typography token '{typography_token}'"),
                    invalid_value: typography_token.clone(),
                    valid_candidates: suggest_candidates(typography_token, &allowed),
                });
            }
            if !is_valid_color_token(color_token) {
                issues.push(ValidationIssue {
                    path: format!("{base}.colorToken"),
                    message: format!("Unknown color token '{color_token}'"),
                    invalid_value: color_token.clone(),
                    valid_candidates: suggest_candidates(color_token, &color_keys),
                });
            }
        }
        NodeKind::Media {
            accent_token,
            radius_token,
            ..
        } => {
            if let Some(tok) = accent_token {
                if !is_valid_color_token(tok) {
                    issues.push(ValidationIssue {
                        path: format!("{base}.accentToken"),
                        message: format!("Unknown color token '{tok}'"),
                        invalid_value: tok.clone(),
                        valid_candidates: suggest_candidates(tok, &color_keys),
                    });
                }
            }
            if let Some(rad) = radius_token {
                if resolve_radius_token(rad).is_none() {
                    let allowed = all_radius_token_keys();
                    issues.push(ValidationIssue {
                        path: format!("{base}.radiusToken"),
                        message: format!("Unknown radius token '{rad}'"),
                        invalid_value: rad.clone(),
                        valid_candidates: suggest_candidates(rad, &allowed),
                    });
                }
            }
        }
        NodeKind::Vector {
            asset_key,
            size,
            color_token,
        } => {
            if resolve_icon(asset_key).is_none() && resolve_vector_rig(asset_key).is_none() {
                let mut allowed = all_icon_keys();
                allowed.extend(all_vector_rig_keys());
                issues.push(ValidationIssue {
                    path: format!("{base}.assetKey"),
                    message: format!("Unknown icon or vector rig '{asset_key}'"),
                    invalid_value: asset_key.clone(),
                    valid_candidates: suggest_candidates(asset_key, &allowed),
                });
            }
            if !is_valid_icon_size(*size) {
                issues.push(ValidationIssue {
                    path: format!("{base}.size"),
                    message: format!("Icon/vector size {size} must be on standard ladder [12, 16, 20, 24, 32, 48]"),
                    invalid_value: size.to_string(),
                    valid_candidates: vec!["16".into(), "20".into(), "24".into()],
                });
            }
            if let Some(tok) = color_token {
                if !is_valid_color_token(tok) {
                    issues.push(ValidationIssue {
                        path: format!("{base}.colorToken"),
                        message: format!("Unknown color token '{tok}'"),
                        invalid_value: tok.clone(),
                        valid_candidates: suggest_candidates(tok, &color_keys),
                    });
                }
            }
        }
        NodeKind::BooleanGroup {
            shapes,
            fill_token,
            stroke_token,
            ..
        } => {
            if shapes.len() < 2 {
                issues.push(ValidationIssue {
                    path: format!("{base}.shapes"),
                    message: "BooleanGroup requires at least 2 primitive shapes".to_string(),
                    invalid_value: shapes.len().to_string(),
                    valid_candidates: vec!["2".into()],
                });
            }
            if !is_valid_color_token(fill_token) {
                issues.push(ValidationIssue {
                    path: format!("{base}.fillToken"),
                    message: format!("Unknown fill color token '{fill_token}'"),
                    invalid_value: fill_token.clone(),
                    valid_candidates: suggest_candidates(fill_token, &color_keys),
                });
            }
            if let Some(st) = stroke_token {
                if !is_valid_color_token(st) {
                    issues.push(ValidationIssue {
                        path: format!("{base}.strokeToken"),
                        message: format!("Unknown stroke color token '{st}'"),
                        invalid_value: st.clone(),
                        valid_candidates: suggest_candidates(st, &color_keys),
                    });
                }
            }
        }
        NodeKind::ComponentInstance {
            component,
            variant,
            props,
            slots,
        } => {
            let Some(spec) = resolve_component(component) else {
                let allowed = all_component_names();
                issues.push(ValidationIssue {
                    path: format!("{base}.component"),
                    message: format!("Unregistered component '{component}'"),
                    invalid_value: component.clone(),
                    valid_candidates: suggest_candidates(component, &allowed),
                });
                return;
            };
            if !spec.variants.contains(&variant.as_str()) {
                issues.push(ValidationIssue {
                    path: format!("{base}.variant"),
                    message: format!("Invalid variant '{variant}' for component '{component}'"),
                    invalid_value: variant.clone(),
                    valid_candidates: spec.variants.iter().take(3).map(|s| s.to_string()).collect(),
                });
            }
            // Check unknown prop keys
            let valid_prop_names: Vec<&'static str> = spec.props.iter().map(|p| p.name).collect();
            for prop_key in props.keys() {
                if !valid_prop_names.contains(&prop_key.as_str()) {
                    issues.push(ValidationIssue {
                        path: format!("{base}.props.{prop_key}"),
                        message: format!("Unknown prop '{prop_key}' on component '{component}'"),
                        invalid_value: prop_key.clone(),
                        valid_candidates: suggest_candidates(prop_key, &valid_prop_names),
                    });
                }
            }
            // Check required props and prop constraints
            for pspec in spec.props {
                let val = props.get(pspec.name);
                if pspec.required && val.is_none() {
                    issues.push(ValidationIssue {
                        path: format!("{base}.props.{}", pspec.name),
                        message: format!("Missing required prop '{}' on '{component}'", pspec.name),
                        invalid_value: "missing".to_string(),
                        valid_candidates: vec![pspec.name.to_string()],
                    });
                    continue;
                }
                let Some(v) = val else { continue };
                match pspec.kind {
                    PropKind::String => {
                        if let Some(s) = v.as_str() {
                            if let Some(min_l) = pspec.min_len {
                                if s.chars().count() < min_l {
                                    issues.push(ValidationIssue {
                                        path: format!("{base}.props.{}", pspec.name),
                                        message: format!("Prop '{}' shorter than min length {min_l}", pspec.name),
                                        invalid_value: s.to_string(),
                                        valid_candidates: vec![],
                                    });
                                }
                            }
                            if pspec.name == "icon" && !s.is_empty() && resolve_icon(s).is_none() {
                                let allowed = all_icon_keys();
                                issues.push(ValidationIssue {
                                    path: format!("{base}.props.icon"),
                                    message: format!("Unknown icon token '{s}'"),
                                    invalid_value: s.to_string(),
                                    valid_candidates: suggest_candidates(s, &allowed),
                                });
                            }
                        } else {
                            issues.push(ValidationIssue {
                                path: format!("{base}.props.{}", pspec.name),
                                message: format!("Prop '{}' must be a string", pspec.name),
                                invalid_value: v.to_string(),
                                valid_candidates: vec![],
                            });
                        }
                    }
                    PropKind::Boolean => {
                        if !v.is_boolean() {
                            issues.push(ValidationIssue {
                                path: format!("{base}.props.{}", pspec.name),
                                message: format!("Prop '{}' must be a boolean", pspec.name),
                                invalid_value: v.to_string(),
                                valid_candidates: vec!["true".into(), "false".into()],
                            });
                        }
                    }
                    PropKind::Number => {
                        if !v.is_number() {
                            issues.push(ValidationIssue {
                                path: format!("{base}.props.{}", pspec.name),
                                message: format!("Prop '{}' must be a number", pspec.name),
                                invalid_value: v.to_string(),
                                valid_candidates: vec![],
                            });
                        }
                    }
                    PropKind::Enum => {
                        if let Some(s) = v.as_str() {
                            if !pspec.enum_values.contains(&s) {
                                issues.push(ValidationIssue {
                                    path: format!("{base}.props.{}", pspec.name),
                                    message: format!("Invalid enum value '{s}' for prop '{}'", pspec.name),
                                    invalid_value: s.to_string(),
                                    valid_candidates: pspec.enum_values.iter().map(|e| e.to_string()).collect(),
                                });
                            }
                        } else {
                            issues.push(ValidationIssue {
                                path: format!("{base}.props.{}", pspec.name),
                                message: format!("Prop '{}' must be an enum string", pspec.name),
                                invalid_value: v.to_string(),
                                valid_candidates: pspec.enum_values.iter().map(|e| e.to_string()).collect(),
                            });
                        }
                    }
                    PropKind::StringArray | PropKind::TableColumns | PropKind::TableRows => {
                        if let Some(arr) = v.as_array() {
                            if let Some(min_l) = pspec.min_len {
                                if arr.len() < min_l {
                                    issues.push(ValidationIssue {
                                        path: format!("{base}.props.{}", pspec.name),
                                        message: format!("Prop '{}' requires at least {min_l} items (got {})", pspec.name, arr.len()),
                                        invalid_value: arr.len().to_string(),
                                        valid_candidates: vec![min_l.to_string()],
                                    });
                                }
                            }
                            if let Some(max_l) = pspec.max_len {
                                if arr.len() > max_l {
                                    issues.push(ValidationIssue {
                                        path: format!("{base}.props.{}", pspec.name),
                                        message: format!("Prop '{}' allows at most {max_l} items (got {})", pspec.name, arr.len()),
                                        invalid_value: arr.len().to_string(),
                                        valid_candidates: vec![max_l.to_string()],
                                    });
                                }
                            }
                        } else {
                            issues.push(ValidationIssue {
                                path: format!("{base}.props.{}", pspec.name),
                                message: format!("Prop '{}' must be an array", pspec.name),
                                invalid_value: v.to_string(),
                                valid_candidates: vec![],
                            });
                        }
                    }
                    PropKind::StepArray => {
                        if let Some(arr) = v.as_array() {
                            if let Some(min_l) = pspec.min_len {
                                if arr.len() < min_l {
                                    issues.push(ValidationIssue {
                                        path: format!("{base}.props.{}", pspec.name),
                                        message: format!("Prop '{}' requires at least {min_l} steps (got {})", pspec.name, arr.len()),
                                        invalid_value: arr.len().to_string(),
                                        valid_candidates: vec![min_l.to_string()],
                                    });
                                }
                            }
                            if let Some(max_l) = pspec.max_len {
                                if arr.len() > max_l {
                                    issues.push(ValidationIssue {
                                        path: format!("{base}.props.{}", pspec.name),
                                        message: format!("Prop '{}' allows at most {max_l} steps (got {})", pspec.name, arr.len()),
                                        invalid_value: arr.len().to_string(),
                                        valid_candidates: vec![max_l.to_string()],
                                    });
                                }
                            }
                            for (idx, item) in arr.iter().enumerate() {
                                let title_ok = item.get("title").and_then(|t| t.as_str()).map(|s| !s.trim().is_empty()).unwrap_or(false);
                                if !title_ok {
                                    issues.push(ValidationIssue {
                                        path: format!("{base}.props.{}[{idx}].title", pspec.name),
                                        message: "Step item requires non-empty 'title' string".to_string(),
                                        invalid_value: item.to_string(),
                                        valid_candidates: vec![],
                                    });
                                }
                                let status = item.get("status").and_then(|s| s.as_str()).unwrap_or("");
                                if !matches!(status, "completed" | "current" | "upcoming") {
                                    issues.push(ValidationIssue {
                                        path: format!("{base}.props.{}[{idx}].status", pspec.name),
                                        message: "Step 'status' must be one of completed|current|upcoming".to_string(),
                                        invalid_value: status.to_string(),
                                        valid_candidates: vec!["completed".into(), "current".into(), "upcoming".into()],
                                    });
                                }
                            }
                        } else {
                            issues.push(ValidationIssue {
                                path: format!("{base}.props.{}", pspec.name),
                                message: format!("Prop '{}' must be an array of step objects", pspec.name),
                                invalid_value: v.to_string(),
                                valid_candidates: vec![],
                            });
                        }
                    }
                }
            }

            // Validate slots
            let valid_slot_names: Vec<&'static str> = spec.slots.iter().map(|s| s.name).collect();
            for (slot_name, child_ids) in slots {
                let Some(sspec) = spec.slots.iter().find(|s| s.name == slot_name) else {
                    issues.push(ValidationIssue {
                        path: format!("{base}.slots.{slot_name}"),
                        message: format!("Unknown slot '{slot_name}' on component '{component}'"),
                        invalid_value: slot_name.clone(),
                        valid_candidates: suggest_candidates(slot_name, &valid_slot_names),
                    });
                    continue;
                };
                if child_ids.len() > sspec.max_children {
                    issues.push(ValidationIssue {
                        path: format!("{base}.slots.{slot_name}"),
                        message: format!(
                            "Slot '{slot_name}' on '{component}' exceeds max {} children (got {})",
                            sspec.max_children,
                            child_ids.len()
                        ),
                        invalid_value: child_ids.len().to_string(),
                        valid_candidates: vec![sspec.max_children.to_string()],
                    });
                }
                for cid in child_ids {
                    if let Some(cnode) = doc.nodes.get(cid) {
                        let type_name = match cnode.kind {
                            NodeKind::Screen { .. } => "Screen",
                            NodeKind::Container { .. } => "Container",
                            NodeKind::ComponentInstance { .. } => "ComponentInstance",
                            NodeKind::Text { .. } => "Text",
                            NodeKind::Media { .. } => "Media",
                            NodeKind::Vector { .. } => "Vector",
                            NodeKind::BooleanGroup { .. } => "BooleanGroup",
                        };
                        if !sspec.allowed_node_types.contains(&type_name) {
                            issues.push(ValidationIssue {
                                path: format!("{base}.slots.{slot_name}"),
                                message: format!(
                                    "Node '{cid}' of type '{type_name}' is not allowed in slot '{slot_name}' of '{component}'"
                                ),
                                invalid_value: type_name.to_string(),
                                valid_candidates: sspec.allowed_node_types.iter().map(|s| s.to_string()).collect(),
                            });
                        }
                    } else {
                        issues.push(ValidationIssue {
                            path: format!("{base}.slots.{slot_name}"),
                            message: format!("Slot child '{cid}' does not exist"),
                            invalid_value: cid.clone(),
                            valid_candidates: vec![],
                        });
                    }
                }
            }
        }
    }
}

pub fn validate_document_semantics(doc: &DesignDocument) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    for sid in &doc.root_screen_ids {
        if !doc.nodes.contains_key(sid) {
            issues.push(ValidationIssue {
                path: "rootScreenIds".to_string(),
                message: format!("Root screen '{sid}' missing from nodes map"),
                invalid_value: sid.clone(),
                valid_candidates: vec![],
            });
        }
    }
    for node in doc.nodes.values() {
        validate_node_semantics(doc, node, &mut issues);
    }

    // Validate motion tokens & vector rig parts
    let dur_keys = all_duration_token_keys();
    let ease_keys = all_easing_token_keys();
    let stag_keys = all_stagger_token_keys();

    for (ti, track) in doc.motion.choreography_tracks.iter().enumerate() {
        if let Some(st) = &track.stagger_token {
            if resolve_stagger_token(st).is_none() {
                issues.push(ValidationIssue {
                    path: format!("motion.choreographyTracks[{ti}].staggerToken"),
                    message: format!("Unknown stagger token '{st}'"),
                    invalid_value: st.clone(),
                    valid_candidates: suggest_candidates(st, &stag_keys),
                });
            }
        }
        for (ii, item) in track.items.iter().enumerate() {
            if resolve_duration_token(&item.duration_token).is_none() {
                issues.push(ValidationIssue {
                    path: format!("motion.choreographyTracks[{ti}].items[{ii}].durationToken"),
                    message: format!("Unknown duration token '{}'", item.duration_token),
                    invalid_value: item.duration_token.clone(),
                    valid_candidates: suggest_candidates(&item.duration_token, &dur_keys),
                });
            }
            if resolve_easing_token(&item.easing_token).is_none() {
                issues.push(ValidationIssue {
                    path: format!("motion.choreographyTracks[{ti}].items[{ii}].easingToken"),
                    message: format!("Unknown easing token '{}'", item.easing_token),
                    invalid_value: item.easing_token.clone(),
                    valid_candidates: suggest_candidates(&item.easing_token, &ease_keys),
                });
            }
        }
    }

    for (vi, vanim) in doc.motion.vector_animations.iter().enumerate() {
        if let Some(node) = doc.nodes.get(&vanim.node_id) {
            if let NodeKind::Vector { asset_key, .. } = &node.kind {
                for (pi, part_track) in vanim.tracks.iter().enumerate() {
                    if !vector_part_exists(asset_key, &part_track.part_id) {
                        let valid_parts: Vec<String> = resolve_vector_rig(asset_key)
                            .map(|r| r.parts.iter().map(|p| p.part_id.to_string()).collect())
                            .unwrap_or_default();
                        issues.push(ValidationIssue {
                            path: format!("motion.vectorAnimations[{vi}].tracks[{pi}].partId"),
                            message: format!(
                                "Unknown partId '{}' for vector rig '{asset_key}'",
                                part_track.part_id
                            ),
                            invalid_value: part_track.part_id.clone(),
                            valid_candidates: valid_parts,
                        });
                    }
                    for (ki, kf) in part_track.keyframes.iter().enumerate() {
                        if let Some(morph_state) = &kf.morph_to {
                            if vector_morph_state_path(asset_key, morph_state, &part_track.part_id).is_none() {
                                let valid_states: Vec<String> = resolve_vector_rig(asset_key)
                                    .map(|r| r.morph_states.iter().map(|s| s.state_name.to_string()).collect())
                                    .unwrap_or_default();
                                issues.push(ValidationIssue {
                                    path: format!("motion.vectorAnimations[{vi}].tracks[{pi}].keyframes[{ki}].morphTo"),
                                    message: format!("Invalid morph state '{morph_state}' on '{asset_key}'"),
                                    invalid_value: morph_state.clone(),
                                    valid_candidates: valid_states,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    issues
}
