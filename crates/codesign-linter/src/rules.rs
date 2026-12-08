use codesign_geometry::RectBox;
use codesign_ir::{
    alpha_composite, contrast_ratio, resolve_color_token, resolve_duration_token,
    resolve_stagger_token, resolve_typography_token, resolve_vector_rig, text_color_token_keys,
    vector_morph_state_path, vector_part_exists, ChoreographyMode, DesignDocument,
    LayoutMode, NodeKind, OverflowBehavior, PatchOp, RgbaColor, SemanticRole, SizingConstraint,
    ThemeMode, ViewportPreset,
};
use codesign_layout::LayoutResult;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const EPSILON: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LintSeverity {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LintIssue {
    pub id: String,
    pub rule_id: String,
    pub severity: LintSeverity,
    pub node_id: String,
    pub screen_id: String,
    pub message: String,
    #[serde(default)]
    pub details: serde_json::Value,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suggested_patch: Vec<PatchOp>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LintReport {
    pub error_count: usize,
    pub warn_count: usize,
    pub info_count: usize,
    pub issues: Vec<LintIssue>,
}

impl LintReport {
    pub fn from_issues(issues: Vec<LintIssue>) -> Self {
        let mut error_count = 0;
        let mut warn_count = 0;
        let mut info_count = 0;
        for i in &issues {
            match i.severity {
                LintSeverity::Error => error_count += 1,
                LintSeverity::Warn => warn_count += 1,
                LintSeverity::Info => info_count += 1,
            }
        }
        Self {
            error_count,
            warn_count,
            info_count,
            issues,
        }
    }

    pub fn summary(&self) -> LintSummary {
        LintSummary {
            error_count: self.error_count,
            warn_count: self.warn_count,
            info_count: self.info_count,
            top_issues: self
                .issues
                .iter()
                .filter(|i| i.severity != LintSeverity::Info)
                .take(6)
                .map(|i| LintSummaryItem {
                    rule_id: i.rule_id.clone(),
                    severity: i.severity,
                    node_id: i.node_id.clone(),
                    message: i.message.clone(),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LintSummary {
    pub error_count: usize,
    pub warn_count: usize,
    pub info_count: usize,
    pub top_issues: Vec<LintSummaryItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LintSummaryItem {
    pub rule_id: String,
    pub severity: LintSeverity,
    pub node_id: String,
    pub message: String,
}

pub fn lint_document(
    doc: &DesignDocument,
    layout: &LayoutResult,
    rules_filter: Option<&[String]>,
    min_severity: LintSeverity,
) -> LintReport {
    let mut issues = Vec::new();
    let canvas_bg = resolve_color_token("$color.bg.canvas", doc.theme)
        .unwrap_or_else(|| RgbaColor::new(248, 250, 252, 1.0));

    for screen_id in &doc.root_screen_ids {
        let Some(screen) = doc.nodes.get(screen_id) else {
            continue;
        };
        let viewport = match screen.kind {
            NodeKind::Screen { viewport, .. } => viewport,
            _ => ViewportPreset::Desktop,
        };
        let mut heading_samples: Vec<(SemanticRole, f32, String)> = Vec::new();
        let mut visited = HashSet::new();

        dfs_lint(
            doc,
            layout,
            screen_id,
            screen_id,
            viewport,
            0,
            canvas_bg,
            &mut heading_samples,
            &mut visited,
            &mut issues,
        );

        // Rule 7: HEADING_HIERARCHY_INVERTED within screen
        check_heading_hierarchy(doc, screen_id, &heading_samples, &mut issues);
    }

    // Motion Rules 11..15
    lint_motion(doc, &mut issues);

    // Filter by rule IDs & minimum severity, assign deterministic issue IDs
    let filtered: Vec<LintIssue> = issues
        .into_iter()
        .filter(|i| i.severity >= min_severity)
        .filter(|i| match rules_filter {
            None => true,
            Some(list) if list.is_empty() => true,
            Some(list) => list.iter().any(|r| r == &i.rule_id),
        })
        .enumerate()
        .map(|(idx, mut issue)| {
            issue.id = format!("lint_{}", idx + 1);
            issue
        })
        .collect();

    LintReport::from_issues(filtered)
}

#[allow(clippy::too_many_arguments)]
fn dfs_lint(
    doc: &DesignDocument,
    layout: &LayoutResult,
    node_id: &str,
    screen_id: &str,
    viewport: ViewportPreset,
    depth: usize,
    parent_effective_bg: RgbaColor,
    heading_samples: &mut Vec<(SemanticRole, f32, String)>,
    visited: &mut HashSet<String>,
    issues: &mut Vec<LintIssue>,
) {
    if !visited.insert(node_id.to_string()) {
        return;
    }
    let Some(node) = doc.nodes.get(node_id) else {
        return;
    };

    // Compose node's own surface background onto parent stack
    let mut effective_bg = parent_effective_bg;
    if let Some(bg_tok) = &node.surface.background_token {
        if let Some(bg_col) = resolve_color_token(bg_tok, doc.theme) {
            effective_bg = alpha_composite(bg_col, parent_effective_bg);
        }
    } else if let NodeKind::ComponentInstance {
        component,
        variant,
        ..
    } = &node.kind
    {
        if let Some(comp_bg) = component_surface_color(component, variant, doc.theme) {
            effective_bg = alpha_composite(comp_bg, parent_effective_bg);
        }
    }

    let node_box = layout.boxes.get(node_id);

    // Rule 8: EXCESSIVE_NESTING_DEPTH
    if depth > 10 {
        issues.push(LintIssue {
            id: String::new(),
            rule_id: "EXCESSIVE_NESTING_DEPTH".to_string(),
            severity: LintSeverity::Warn,
            node_id: node_id.to_string(),
            screen_id: screen_id.to_string(),
            message: format!("Node '{node_id}' nesting depth ({depth}) exceeds 10 levels"),
            details: serde_json::json!({ "depth": depth, "flattenable": false }),
            suggested_patch: vec![],
        });
    } else if let NodeKind::Container { children } = &node.kind {
        let is_unstyled = node.surface.background_token.is_none()
            && node.surface.border_token.is_none()
            && node.surface.shadow_token.is_none()
            && node.layout.padding.top == "$space.0"
            && node.layout.padding.right == "$space.0"
            && node.layout.padding.bottom == "$space.0"
            && node.layout.padding.left == "$space.0"
            && node.layout.overlay.is_none();
        if is_unstyled && children.len() == 1 && depth > 1 {
            let child_id = children[0].clone();
            let mut suggested_patch = Vec::new();
            if let Some((parent_id, slot_opt)) = doc.find_parent(node_id) {
                suggested_patch.push(PatchOp::MoveNode {
                    node_id: child_id.clone(),
                    new_parent_id: parent_id,
                    new_slot: slot_opt,
                    index: None,
                });
                suggested_patch.push(PatchOp::RemoveNode {
                    node_id: node_id.to_string(),
                });
            }
            issues.push(LintIssue {
                id: String::new(),
                rule_id: "EXCESSIVE_NESTING_DEPTH".to_string(),
                severity: LintSeverity::Warn,
                node_id: node_id.to_string(),
                screen_id: screen_id.to_string(),
                message: format!(
                    "Unstyled single-child wrapper container '{node_id}' can be flattened"
                ),
                details: serde_json::json!({ "depth": depth, "flattenableNodeId": node_id, "singleChildId": child_id }),
                suggested_patch,
            });
        }
    }

    // Rule 3: TEXT_TRUNCATED & Rule 5: CONTRAST_BELOW_WCAG_AA & Rule 7 collector
    match &node.kind {
        NodeKind::Text {
            typography_token,
            color_token,
            ..
        } => {
            let spec = resolve_typography_token(typography_token);
            let font_size = spec.map(|s| s.font_size).unwrap_or(14.0);
            let bold = spec.map(|s| s.font_weight >= 600).unwrap_or(false);

            if matches!(
                node.semantic_role,
                SemanticRole::H1 | SemanticRole::H2 | SemanticRole::H3 | SemanticRole::Paragraph
            ) {
                heading_samples.push((node.semantic_role, font_size, node.id.clone()));
            }

            if let Some(tm) = layout.text_metrics.get(node_id) {
                if tm.clipped {
                    let mut patch = Vec::new();
                    if let Some(fixed_owner) = find_fixed_height_ancestor(doc, node_id) {
                        if let Some(owner_node) = doc.nodes.get(&fixed_owner) {
                            let mut next_layout = owner_node.layout.clone();
                            next_layout.height = SizingConstraint::Hug;
                            patch.push(PatchOp::UpdateNode {
                                node_id: fixed_owner.clone(),
                                name: None,
                                semantic_role: None,
                                shared_id: None,
                                layout: Some(next_layout),
                                surface: None,
                                interaction: None,
                                kind: None,
                            });
                        }
                    }
                    if let NodeKind::Text {
                        content,
                        typography_token,
                        color_token,
                        max_lines: Some(_),
                        align,
                    } = &node.kind
                    {
                        patch.push(PatchOp::UpdateNode {
                            node_id: node.id.clone(),
                            name: None,
                            semantic_role: None,
                            shared_id: None,
                            layout: None,
                            surface: None,
                            interaction: None,
                            kind: Some(NodeKind::Text {
                                content: content.clone(),
                                typography_token: typography_token.clone(),
                                color_token: color_token.clone(),
                                max_lines: None,
                                align: align.clone(),
                            }),
                        });
                    }
                    issues.push(LintIssue {
                        id: String::new(),
                        rule_id: "TEXT_TRUNCATED".to_string(),
                        severity: LintSeverity::Error,
                        node_id: node_id.to_string(),
                        screen_id: screen_id.to_string(),
                        message: format!(
                            "Text node '{node_id}' is truncated (naturalHeight={:.1}px)",
                            tm.natural_height
                        ),
                        details: serde_json::json!({
                            "naturalHeight": tm.natural_height,
                            "renderedHeight": node_box.map(|b| b.height).unwrap_or(0.0),
                            "clipped": tm.clipped,
                        }),
                        suggested_patch: patch,
                    });
                }
            }

            if let Some(fg) = resolve_color_token(color_token, doc.theme) {
                let ratio = contrast_ratio(fg, effective_bg);
                let is_large = font_size >= 24.0 || (bold && font_size >= 18.66);
                let required = if is_large { 3.0 } else { 4.5 };
                if ratio < required {
                    let best = find_best_aa_text_token(effective_bg, doc.theme, required);
                    let mut patch = Vec::new();
                    if let Some((best_tok, _)) = &best {
                        if let NodeKind::Text {
                            content,
                            typography_token,
                            max_lines,
                            align,
                            ..
                        } = &node.kind
                        {
                            patch.push(PatchOp::UpdateNode {
                                node_id: node.id.clone(),
                                name: None,
                                semantic_role: None,
                                shared_id: None,
                                layout: None,
                                surface: None,
                                interaction: None,
                                kind: Some(NodeKind::Text {
                                    content: content.clone(),
                                    typography_token: typography_token.clone(),
                                    color_token: best_tok.clone(),
                                    max_lines: *max_lines,
                                    align: align.clone(),
                                }),
                            });
                        }
                    }
                    issues.push(LintIssue {
                        id: String::new(),
                        rule_id: "CONTRAST_BELOW_WCAG_AA".to_string(),
                        severity: LintSeverity::Error,
                        node_id: node_id.to_string(),
                        screen_id: screen_id.to_string(),
                        message: format!(
                            "Text contrast {ratio:.2}:1 below WCAG AA ({required:.1}:1) for '{color_token}'"
                        ),
                        details: serde_json::json!({
                            "contrastRatio": ratio,
                            "requiredRatio": required,
                            "foregroundToken": color_token,
                            "effectiveBackground": effective_bg.to_hex_opaque(),
                            "suggestedToken": best.as_ref().map(|b| &b.0),
                        }),
                        suggested_patch: patch,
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
            // Rule 4: BUTTON_TEXT_WRAPPED
            if matches!(component.as_str(), "Button" | "Badge") {
                if let Some(tm) = layout.text_metrics.get(node_id) {
                    if tm.line_count > 1 {
                        let mut patch = Vec::new();
                        let label = props.get("label").and_then(|v| v.as_str()).unwrap_or("");
                        let parent_w = node_box
                            .and_then(|b| b.parent_id.as_ref())
                            .and_then(|pid| layout.boxes.get(pid))
                            .map(|pb| pb.width)
                            .unwrap_or(0.0);
                        let can_hug = parent_w >= tm.natural_width + 40.0
                            && !matches!(node.layout.width, SizingConstraint::Hug);
                        if can_hug {
                            let mut next_layout = node.layout.clone();
                            next_layout.width = SizingConstraint::Hug;
                            patch.push(PatchOp::UpdateNode {
                                node_id: node.id.clone(),
                                name: None,
                                semantic_role: None,
                                shared_id: None,
                                layout: Some(next_layout),
                                surface: None,
                                interaction: None,
                                kind: None,
                            });
                        }
                        let max_chars = ((label.chars().count() as f32)
                            * (node_box.map(|b| b.width).unwrap_or(100.0) / tm.natural_width.max(1.0)))
                            .floor()
                            .max(4.0) as usize;
                        issues.push(LintIssue {
                            id: String::new(),
                            rule_id: "BUTTON_TEXT_WRAPPED".to_string(),
                            severity: LintSeverity::Error,
                            node_id: node_id.to_string(),
                            screen_id: screen_id.to_string(),
                            message: format!(
                                "{component} '{node_id}' label wrapped onto {} lines (must stay single-line)",
                                tm.line_count
                            ),
                            details: serde_json::json!({
                                "lineCount": tm.line_count,
                                "canUseHug": can_hug,
                                "recommendedMaxChars": max_chars,
                            }),
                            suggested_patch: patch,
                        });
                    }
                }
            }

            // Rule 6: TOUCH_TARGET_TOO_SMALL
            if codesign_ir::component_is_interactive(component, variant) {
                if let Some(cbox) = node_box {
                    let too_small = if viewport.is_mobile() {
                        cbox.width < 44.0 - EPSILON || cbox.height < 44.0 - EPSILON
                    } else {
                        cbox.height < 24.0 - EPSILON
                    };
                    if too_small {
                        let mut patch = Vec::new();
                        let mut next_layout = node.layout.clone();
                        let modified_layout = true;
                        if matches!(next_layout.height, SizingConstraint::Fixed(_)) {
                            next_layout.height = SizingConstraint::Hug;
                        }
                        if matches!(next_layout.width, SizingConstraint::Fixed(_)) && viewport.is_mobile() {
                            next_layout.width = SizingConstraint::Hug;
                        }
                        if viewport.is_mobile() {
                            next_layout.min_height = Some(44.0);
                            if matches!(component.as_str(), "IconButton") {
                                next_layout.min_width = Some(44.0);
                            }
                        } else {
                            next_layout.min_height = Some(32.0);
                        }
                        let mut next_props = props.clone();
                        let mut modified_kind = false;
                        if matches!(component.as_str(), "Button" | "IconButton") {
                            let target_sz = if viewport.is_mobile() { "lg" } else { "md" };
                            if next_props.get("size").and_then(|v| v.as_str()) != Some(target_sz) {
                                next_props.insert("size".to_string(), serde_json::json!(target_sz));
                                modified_kind = true;
                            }
                        }
                        if modified_layout || modified_kind {
                            patch.push(PatchOp::UpdateNode {
                                node_id: node.id.clone(),
                                name: None,
                                semantic_role: None,
                                shared_id: None,
                                layout: if modified_layout { Some(next_layout) } else { None },
                                surface: None,
                                interaction: None,
                                kind: if modified_kind {
                                    Some(NodeKind::ComponentInstance {
                                        component: component.clone(),
                                        variant: variant.clone(),
                                        props: next_props,
                                        slots: slots.clone(),
                                    })
                                } else {
                                    None
                                },
                            });
                        }
                        issues.push(LintIssue {
                            id: String::new(),
                            rule_id: "TOUCH_TARGET_TOO_SMALL".to_string(),
                            severity: LintSeverity::Error,
                            node_id: node_id.to_string(),
                            screen_id: screen_id.to_string(),
                            message: format!(
                                "Interactive {component} '{node_id}' target ({:.0}x{:.0}px) too small for {:?}",
                                cbox.width, cbox.height, viewport
                            ),
                            details: serde_json::json!({
                                "width": cbox.width,
                                "height": cbox.height,
                                "viewport": viewport,
                            }),
                            suggested_patch: patch,
                        });
                    }
                }
            }
        }
        NodeKind::BooleanGroup { op, shapes, fill_token, stroke_token, width, height } => {
            // Rule 10: EMPTY_BOOLEAN_RESULT
            if let Some(baked) = layout.baked_booleans.get(node_id) {
                if baked.is_empty {
                    let patch = vec![PatchOp::UpdateNode {
                        node_id: node.id.clone(),
                        name: None,
                        semantic_role: None,
                        shared_id: None,
                        layout: None,
                        surface: None,
                        interaction: None,
                        kind: Some(NodeKind::BooleanGroup {
                            op: codesign_ir::BooleanOp::Union,
                            shapes: shapes.clone(),
                            fill_token: fill_token.clone(),
                            stroke_token: stroke_token.clone(),
                            width: *width,
                            height: *height,
                        }),
                    }];
                    issues.push(LintIssue {
                        id: String::new(),
                        rule_id: "EMPTY_BOOLEAN_RESULT".to_string(),
                        severity: LintSeverity::Error,
                        node_id: node_id.to_string(),
                        screen_id: screen_id.to_string(),
                        message: format!(
                            "BooleanGroup '{node_id}' ({op:?}) produced empty area ({:.4})",
                            baked.area
                        ),
                        details: serde_json::json!({ "op": op, "area": baked.area }),
                        suggested_patch: patch,
                    });
                }
            }
        }
        _ => {}
    }

    // Check child containment, sibling collision (Sweep-and-Prune), and shadow clipping
    let child_ids = node.child_ids();
    if !child_ids.is_empty() {
        let is_scroll = node.layout.overflow == OverflowBehavior::Scroll;
        let is_clip = node.layout.overflow == OverflowBehavior::Clip;
        let parent_rect = node_box.map(|b| b.as_rect());

        // Rule 1: CHILD_OVERFLOW_PARENT & Rule 9: SHADOW_CLIPPED_BY_PARENT
        if let Some(prect) = parent_rect {
            for cid in &child_ids {
                let Some(cnode) = doc.nodes.get(*cid) else { continue };
                if cnode.layout.overlay.is_some() {
                    continue;
                }
                let Some(cbox) = layout.boxes.get(*cid) else { continue };
                let crect = cbox.as_rect();

                if !is_scroll && !prect.contains_rect(&crect, EPSILON) {
                    let mut patch = Vec::new();
                    if node.layout.mode == LayoutMode::Flex && !node.layout.wrap && node.layout.direction == codesign_ir::FlexDirection::Row {
                        let mut nl = node.layout.clone();
                        nl.wrap = true;
                        patch.push(PatchOp::UpdateNode {
                            node_id: node.id.clone(),
                            name: None,
                            semantic_role: None,
                            shared_id: None,
                            layout: Some(nl),
                            surface: None,
                            interaction: None,
                            kind: None,
                        });
                    } else if node.layout.mode == LayoutMode::Grid && node.layout.grid_columns.unwrap_or(1) > 1 {
                        let mut nl = node.layout.clone();
                        nl.grid_columns = Some(nl.grid_columns.unwrap_or(2).saturating_sub(1).max(1));
                        patch.push(PatchOp::UpdateNode {
                            node_id: node.id.clone(),
                            name: None,
                            semantic_role: None,
                            shared_id: None,
                            layout: Some(nl),
                            surface: None,
                            interaction: None,
                            kind: None,
                        });
                    } else if !matches!(cnode.layout.width, SizingConstraint::Fill) {
                        let mut cl = cnode.layout.clone();
                        cl.width = SizingConstraint::Fill;
                        patch.push(PatchOp::UpdateNode {
                            node_id: cnode.id.clone(),
                            name: None,
                            semantic_role: None,
                            shared_id: None,
                            layout: Some(cl),
                            surface: None,
                            interaction: None,
                            kind: None,
                        });
                    }

                    issues.push(LintIssue {
                        id: String::new(),
                        rule_id: "CHILD_OVERFLOW_PARENT".to_string(),
                        severity: LintSeverity::Error,
                        node_id: (*cid).to_string(),
                        screen_id: screen_id.to_string(),
                        message: format!(
                            "Child '{cid}' ({:.1}x{:.1} at {:.1},{:.1}) overflows parent '{}' ({:.1}x{:.1} at {:.1},{:.1})",
                            crect.width, crect.height, crect.x, crect.y,
                            node.id, prect.width, prect.height, prect.x, prect.y
                        ),
                        details: serde_json::json!({
                            "parentId": node.id,
                            "childBox": crect,
                            "parentBox": prect,
                        }),
                        suggested_patch: patch,
                    });
                }

                // Rule 9: SHADOW_CLIPPED_BY_PARENT
                if is_clip
                    && (cnode.surface.shadow_token.as_deref().unwrap_or("$shadow.none") != "$shadow.none"
                        || cnode.surface.blur_token.as_deref().unwrap_or("$blur.none") != "$blur.none")
                    && !prect.contains_rect(&cbox.paint_bounds, EPSILON)
                {
                    let mut nl = node.layout.clone();
                    nl.overflow = OverflowBehavior::Visible;
                    issues.push(LintIssue {
                        id: String::new(),
                        rule_id: "SHADOW_CLIPPED_BY_PARENT".to_string(),
                        severity: LintSeverity::Warn,
                        node_id: (*cid).to_string(),
                        screen_id: screen_id.to_string(),
                        message: format!(
                            "Parent '{}' has overflow:clip and clips shadow/blur PaintBounds of '{cid}'",
                            node.id
                        ),
                        details: serde_json::json!({
                            "parentId": node.id,
                            "paintBounds": cbox.paint_bounds,
                            "parentBox": prect,
                        }),
                        suggested_patch: vec![PatchOp::UpdateNode {
                            node_id: node.id.clone(),
                            name: None,
                            semantic_role: None,
                            shared_id: None,
                            layout: Some(nl),
                            surface: None,
                            interaction: None,
                            kind: None,
                        }],
                    });
                }
            }
        }

        // Rule 2: SIBLING_COLLISION via Sweep-and-Prune on non-overlay siblings
        let mut sibling_boxes: Vec<(String, RectBox)> = child_ids
            .iter()
            .filter_map(|cid| {
                let cnode = doc.nodes.get(*cid)?;
                if cnode.layout.overlay.is_some() {
                    return None;
                }
                let b = layout.boxes.get(*cid)?;
                if b.width < 0.1 || b.height < 0.1 {
                    return None;
                }
                Some(((*cid).to_string(), b.as_rect()))
            })
            .collect();

        sibling_boxes.sort_by(|a, b| a.1.x.partial_cmp(&b.1.x).unwrap_or(std::cmp::Ordering::Equal));
        for i in 0..sibling_boxes.len() {
            let (id_a, ra) = &sibling_boxes[i];
            for j in (i + 1)..sibling_boxes.len() {
                let (id_b, rb) = &sibling_boxes[j];
                if rb.x >= ra.right() - EPSILON {
                    break; // Sweep-and-Prune early exit!
                }
                if ra.intersects(rb, EPSILON) {
                    let mut patch = Vec::new();
                    if node.layout.gap_token == "$space.0" {
                        let mut nl = node.layout.clone();
                        nl.gap_token = "$space.3".to_string();
                        patch.push(PatchOp::UpdateNode {
                            node_id: node.id.clone(),
                            name: None,
                            semantic_role: None,
                            shared_id: None,
                            layout: Some(nl),
                            surface: None,
                            interaction: None,
                            kind: None,
                        });
                    }
                    if let Some(nb) = doc.nodes.get(id_b) {
                        if matches!(nb.layout.width, SizingConstraint::Fixed(_))
                            || matches!(nb.layout.height, SizingConstraint::Fixed(_))
                        {
                            let mut nl = nb.layout.clone();
                            if matches!(nl.width, SizingConstraint::Fixed(_)) {
                                nl.width = SizingConstraint::Hug;
                            }
                            if matches!(nl.height, SizingConstraint::Fixed(_)) {
                                nl.height = SizingConstraint::Hug;
                            }
                            patch.push(PatchOp::UpdateNode {
                                node_id: id_b.clone(),
                                name: None,
                                semantic_role: None,
                                shared_id: None,
                                layout: Some(nl),
                                surface: None,
                                interaction: None,
                                kind: None,
                            });
                        }
                    }
                    issues.push(LintIssue {
                        id: String::new(),
                        rule_id: "SIBLING_COLLISION".to_string(),
                        severity: LintSeverity::Error,
                        node_id: id_b.clone(),
                        screen_id: screen_id.to_string(),
                        message: format!(
                            "Non-overlay siblings '{id_a}' and '{id_b}' intersect inside '{}'",
                            node.id
                        ),
                        details: serde_json::json!({
                            "siblingA": id_a,
                            "siblingB": id_b,
                            "boxA": ra,
                            "boxB": rb,
                        }),
                        suggested_patch: patch,
                    });
                }
            }
        }

        // Recurse into children
        for cid in child_ids {
            dfs_lint(
                doc,
                layout,
                cid,
                screen_id,
                viewport,
                depth + 1,
                effective_bg,
                heading_samples,
                visited,
                issues,
            );
        }
    }
}

fn find_fixed_height_ancestor(doc: &DesignDocument, start_id: &str) -> Option<String> {
    let mut cursor = Some(start_id.to_string());
    let mut guard = 0;
    while let Some(curr) = cursor {
        if guard > 32 {
            break;
        }
        guard += 1;
        if let Some(n) = doc.nodes.get(&curr) {
            if matches!(n.layout.height, SizingConstraint::Fixed(_)) {
                return Some(curr);
            }
        }
        cursor = doc.find_parent(&curr).map(|(p, _)| p);
    }
    None
}

fn find_best_aa_text_token(bg: RgbaColor, theme: ThemeMode, required: f64) -> Option<(String, f64)> {
    let mut candidates = Vec::new();
    for key in text_color_token_keys() {
        if let Some(fg) = resolve_color_token(key, theme) {
            let r = contrast_ratio(fg, bg);
            if r >= required {
                candidates.push((key.to_string(), r));
            }
        }
    }
    // Prefer standard primary/secondary/onBrand/inverse that passes cleanly
    candidates.sort_by(|a, b| {
        let rank = |k: &str| match k {
            "$color.text.primary" => 0,
            "$color.text.onBrand" => 1,
            "$color.text.secondary" => 2,
            "$color.text.inverse" => 3,
            _ => 4,
        };
        rank(&a.0).cmp(&rank(&b.0))
    });
    candidates.into_iter().next()
}

fn component_surface_color(component: &str, variant: &str, theme: ThemeMode) -> Option<RgbaColor> {
    let tok = match (component, variant) {
        ("Button", "primary") => "$color.brand.primary",
        ("Button", "danger") => "$color.status.danger",
        ("Button", "secondary") => "$color.surface.subtle",
        ("Card", "subtle") => "$color.surface.subtle",
        ("Card", _) | ("ModalDialog", _) | ("DataTable", _) | ("Navbar", "solid") | ("Sidebar", _) => {
            "$color.surface.card"
        }
        ("AlertBanner", "success") => "$color.status.successSoft",
        ("AlertBanner", "warning") => "$color.status.warningSoft",
        ("AlertBanner", "danger") => "$color.status.dangerSoft",
        ("AlertBanner", _) => "$color.status.infoSoft",
        ("StatCard", "highlighted") => "$color.brand.soft",
        ("StatCard", _) => "$color.surface.card",
        _ => return None,
    };
    resolve_color_token(tok, theme)
}

fn check_heading_hierarchy(
    doc: &DesignDocument,
    screen_id: &str,
    samples: &[(SemanticRole, f32, String)],
    issues: &mut Vec<LintIssue>,
) {
    let rank = |role: SemanticRole| -> usize {
        match role {
            SemanticRole::H1 => 1,
            SemanticRole::H2 => 2,
            SemanticRole::H3 => 3,
            SemanticRole::Paragraph => 4,
            _ => 5,
        }
    };
    let expected_token = |role: SemanticRole| -> &'static str {
        match role {
            SemanticRole::H1 => "$type.heading.lg",
            SemanticRole::H2 => "$type.heading.md",
            SemanticRole::H3 => "$type.heading.sm",
            _ => "$type.body.md",
        }
    };

    for (r_low, sz_low, id_low) in samples {
        for (r_high, sz_high, id_high) in samples {
            if rank(*r_low) > rank(*r_high) && *sz_low > *sz_high + 0.1 {
                let mut patch = Vec::new();
                if let Some(node) = doc.nodes.get(id_low) {
                    if let NodeKind::Text {
                        content,
                        color_token,
                        max_lines,
                        align,
                        ..
                    } = &node.kind
                    {
                        patch.push(PatchOp::UpdateNode {
                            node_id: id_low.clone(),
                            name: None,
                            semantic_role: None,
                            shared_id: None,
                            layout: None,
                            surface: None,
                            interaction: None,
                            kind: Some(NodeKind::Text {
                                content: content.clone(),
                                typography_token: expected_token(*r_low).to_string(),
                                color_token: color_token.clone(),
                                max_lines: *max_lines,
                                align: align.clone(),
                            }),
                        });
                    }
                }
                issues.push(LintIssue {
                    id: String::new(),
                    rule_id: "HEADING_HIERARCHY_INVERTED".to_string(),
                    severity: LintSeverity::Warn,
                    node_id: id_low.clone(),
                    screen_id: screen_id.to_string(),
                    message: format!(
                        "{r_low:?} '{id_low}' ({sz_low}px) is larger than {r_high:?} '{id_high}' ({sz_high}px)"
                    ),
                    details: serde_json::json!({
                        "lowerRole": format!("{r_low:?}"),
                        "lowerSize": sz_low,
                        "higherRole": format!("{r_high:?}"),
                        "higherSize": sz_high,
                    }),
                    suggested_patch: patch,
                });
                break;
            }
        }
    }
}

fn lint_motion(doc: &DesignDocument, issues: &mut Vec<LintIssue>) {
    let mut infinite_count_by_screen: BTreeMap<String, usize> = BTreeMap::new();
    let mut has_spatial_motion = false;

    // Micro-interactions on nodes
    for (id, node) in &doc.nodes {
        let screen_id = doc.screen_of(id).unwrap_or_else(|| "global".to_string());
        if let Some(inter) = &node.interaction {
            let dur = resolve_duration_token(&inter.transition.duration_token).unwrap_or(180);
            if dur > 350 {
                let mut next_inter = inter.clone();
                next_inter.transition.duration_token = "$duration.fast".to_string();
                issues.push(LintIssue {
                    id: String::new(),
                    rule_id: "DURATION_OUT_OF_BUDGET".to_string(),
                    severity: LintSeverity::Warn,
                    node_id: id.clone(),
                    screen_id: screen_id.clone(),
                    message: format!(
                        "Micro-interaction on '{id}' duration ({dur}ms) exceeds 350ms budget"
                    ),
                    details: serde_json::json!({ "durationMs": dur, "budgetMs": 350 }),
                    suggested_patch: vec![PatchOp::UpdateNode {
                        node_id: id.clone(),
                        name: None,
                        semantic_role: None,
                        shared_id: None,
                        layout: None,
                        surface: None,
                        interaction: Some(Some(next_inter)),
                        kind: None,
                    }],
                });
            }
            for ov in inter.states.values() {
                if ov.translate_x.is_some()
                    || ov.translate_y.is_some()
                    || ov.scale.is_some()
                    || ov.rotate_deg.is_some()
                {
                    has_spatial_motion = true;
                }
            }
        }
    }

    // Choreography tracks
    for track in &doc.motion.choreography_tracks {
        let stagger_ms = track
            .stagger_token
            .as_deref()
            .and_then(resolve_stagger_token)
            .unwrap_or(0);
        let mut cursor_ms = 0u32;
        let mut max_end_ms = 0u32;

        for (idx, item) in track.items.iter().enumerate() {
            has_spatial_motion = true;
            let dur = resolve_duration_token(&item.duration_token).unwrap_or(300);
            let start = match track.mode {
                ChoreographyMode::Parallel => item.delay_ms,
                ChoreographyMode::Sequence => cursor_ms + item.delay_ms,
                ChoreographyMode::Stagger => (idx as u32) * stagger_ms + item.delay_ms,
            };
            let end = start + dur;
            cursor_ms = end;
            max_end_ms = max_end_ms.max(end);

            if item.loop_infinite {
                *infinite_count_by_screen
                    .entry(track.screen_id.clone())
                    .or_insert(0) += 1;
            }

            // Non-GPU property guard
            const GPU_SAFE: &[&str] = &["translate", "translateX", "translateY", "scale", "rotate", "opacity"];
            for prop in &item.extra_properties {
                if !GPU_SAFE.contains(&prop.as_str()) {
                    issues.push(LintIssue {
                        id: String::new(),
                        rule_id: "NON_GPU_MOTION_PROPERTY".to_string(),
                        severity: LintSeverity::Warn,
                        node_id: item.node_id.clone(),
                        screen_id: track.screen_id.clone(),
                        message: format!(
                            "Choreography item '{}' uses non-GPU-compositable property '{prop}'",
                            item.node_id
                        ),
                        details: serde_json::json!({ "property": prop }),
                        suggested_patch: vec![],
                    });
                }
            }
        }

        if max_end_ms > 1200 {
            issues.push(LintIssue {
                id: String::new(),
                rule_id: "DURATION_OUT_OF_BUDGET".to_string(),
                severity: LintSeverity::Warn,
                node_id: track.screen_id.clone(),
                screen_id: track.screen_id.clone(),
                message: format!(
                    "Choreography track '{}' total entrance ({max_end_ms}ms) exceeds 1200ms budget",
                    track.name
                ),
                details: serde_json::json!({ "totalMs": max_end_ms, "budgetMs": 1200 }),
                suggested_patch: vec![],
            });
        }
    }

    // Vector rig animations (Rules 11, 13, 14)
    for vanim in &doc.motion.vector_animations {
        let screen_id = doc.screen_of(&vanim.node_id).unwrap_or_else(|| "global".to_string());
        let asset_key = doc.nodes.get(&vanim.node_id).and_then(|n| match &n.kind {
            NodeKind::Vector { asset_key, .. } => Some(asset_key.as_str()),
            _ => None,
        });

        for track in &vanim.tracks {
            has_spatial_motion = true;
            if track.loop_infinite {
                *infinite_count_by_screen
                    .entry(screen_id.clone())
                    .or_insert(0) += 1;
            }
            if let Some(akey) = asset_key {
                if resolve_vector_rig(akey).is_some() && !vector_part_exists(akey, &track.part_id) {
                    issues.push(LintIssue {
                        id: String::new(),
                        rule_id: "INVALID_VECTOR_PART".to_string(),
                        severity: LintSeverity::Error,
                        node_id: vanim.node_id.clone(),
                        screen_id: screen_id.clone(),
                        message: format!(
                            "Vector animation on '{}' references invalid partId '{}'",
                            vanim.node_id, track.part_id
                        ),
                        details: serde_json::json!({ "assetKey": akey, "partId": track.part_id }),
                        suggested_patch: vec![],
                    });
                }
                for kf in &track.keyframes {
                    if let Some(morph_state) = &kf.morph_to {
                        if vector_morph_state_path(akey, morph_state, &track.part_id).is_none() {
                            issues.push(LintIssue {
                                id: String::new(),
                                rule_id: "INVALID_VECTOR_PART".to_string(),
                                severity: LintSeverity::Error,
                                node_id: vanim.node_id.clone(),
                                screen_id: screen_id.clone(),
                                message: format!(
                                    "Invalid morph state '{morph_state}' on vector rig '{akey}' part '{}'",
                                    track.part_id
                                ),
                                details: serde_json::json!({ "morphState": morph_state, "partId": track.part_id }),
                                suggested_patch: vec![],
                            });
                        }
                    }
                }
            }

            // Check resting state (at ~ 1.0)
            if !track.loop_infinite {
                if let Some(last) = track.keyframes.iter().max_by(|a, b| a.at.partial_cmp(&b.at).unwrap_or(std::cmp::Ordering::Equal)) {
                    let broken_opacity = last.opacity.map(|o| o < 0.05).unwrap_or(false);
                    let broken_scale = last.scale.map(|s| s < 0.05).unwrap_or(false);
                    if broken_opacity || broken_scale {
                        issues.push(LintIssue {
                            id: String::new(),
                            rule_id: "RESTING_STATE_BROKEN".to_string(),
                            severity: LintSeverity::Error,
                            node_id: vanim.node_id.clone(),
                            screen_id: screen_id.clone(),
                            message: format!(
                                "Vector part '{}' resting frame (t=1.0) leaves element invisible/collapsed",
                                track.part_id
                            ),
                            details: serde_json::json!({
                                "partId": track.part_id,
                                "endOpacity": last.opacity,
                                "endScale": last.scale,
                            }),
                            suggested_patch: vec![],
                        });
                    }
                }
            }
        }
    }

    // Rule 13: MOTION_OVERLOAD (> 2 infinite animations on same screen)
    for (sid, count) in infinite_count_by_screen {
        if count > 2 {
            issues.push(LintIssue {
                id: String::new(),
                rule_id: "MOTION_OVERLOAD".to_string(),
                severity: LintSeverity::Warn,
                node_id: sid.clone(),
                screen_id: sid,
                message: format!("Screen has {count} concurrent infinite-loop animations (limit 2)"),
                details: serde_json::json!({ "infiniteLoopCount": count, "maxRecommended": 2 }),
                suggested_patch: vec![],
            });
        }
    }

    if has_spatial_motion {
        issues.push(LintIssue {
            id: String::new(),
            rule_id: "REDUCED_MOTION_FALLBACK".to_string(),
            severity: LintSeverity::Info,
            node_id: doc.root_screen_ids.first().cloned().unwrap_or_else(|| "doc".into()),
            screen_id: doc.root_screen_ids.first().cloned().unwrap_or_else(|| "doc".into()),
            message: "Engine prefers-reduced-motion fallback enabled: spatial displacement degrades to opacity fade".to_string(),
            details: serde_json::json!({ "active": true }),
            suggested_patch: vec![],
        });
    }
}
