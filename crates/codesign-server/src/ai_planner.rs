use codesign_engine::{auto_heal_engine, DesignEngine, PatchError};
use codesign_ir::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiCommandRequest {
    pub prompt: String,
    #[serde(default)]
    pub selected_node_id: Option<String>,
    #[serde(default)]
    pub mentioned_node_ids: Vec<String>,
    #[serde(default)]
    pub approved_locked_node_ids: Vec<String>,
    #[serde(default = "default_true")]
    pub auto_relock: bool,
    #[serde(default)]
    pub pending_ops: Option<Vec<PatchOp>>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiCommandStage {
    pub stage: String,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiCommandResponse {
    pub status: String, // "applied" | "needsLockApproval" | "error"
    pub summary: String,
    pub stages: Vec<AiCommandStage>,
    pub revision: u64,
    pub affected_node_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locked_node_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relocked_node_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_ops: Vec<PatchOp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lint_error_count: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

pub fn execute_ai_command(engine: &mut DesignEngine, req: AiCommandRequest) -> AiCommandResponse {
    let lower = req.prompt.to_lowercase();
    let rev = engine.document().revision;

    let mut stages = vec![
        AiCommandStage {
            stage: "Plan".into(),
            status: "done".into(),
            detail: format!("Parsed intent: {}", req.prompt),
        },
        AiCommandStage {
            stage: "Skeleton".into(),
            status: "done".into(),
            detail: "Resolved target semantic container & Design Tokens".into(),
        },
    ];

    // If re-submitting approved pendingOps from the Lock Negotiation Bar:
    let (ops, summary) = if let Some(pending) = req.pending_ops.clone().filter(|p| !p.is_empty()) {
        (pending, format!("Approved locked subtree edit: {}", req.prompt))
    } else {
        plan_deterministic_ops(engine, &req, &lower)
    };

    if ops.is_empty() && (lower.contains("修复") || lower.contains("heal") || lower.contains("fix")) {
        let heal = auto_heal_engine(engine, 3);
        stages.push(AiCommandStage {
            stage: "Populate".into(),
            status: "done".into(),
            detail: "Collected Linter suggestedPatch operations".into(),
        });
        stages.push(AiCommandStage {
            stage: "Polish".into(),
            status: "done".into(),
            detail: format!("Auto-heal ran {} round(s); final errors: {}", heal.rounds_run, heal.final_errors),
        });
        return AiCommandResponse {
            status: "applied".into(),
            summary: format!("Linter auto-heal: {} -> {} errors", heal.initial_errors, heal.final_errors),
            stages,
            revision: engine.document().revision,
            affected_node_ids: vec![],
            locked_node_ids: vec![],
            relocked_node_ids: vec![],
            pending_ops: vec![],
            lint_error_count: Some(heal.final_errors),
            message: Some(heal.stopped_reason),
        };
    }

    stages.push(AiCommandStage {
        stage: "Populate".into(),
        status: "done".into(),
        detail: format!("Constructed {} strict IR PatchOp(s)", ops.len()),
    });

    let patch_req = PatchRequest {
        base_revision: rev,
        summary: summary.clone(),
        dry_run: false,
        ops: ops.clone(),
        approved_locked_node_ids: req.approved_locked_node_ids.clone(),
        auto_relock: req.auto_relock,
    };

    match engine.apply_patch(patch_req) {
        Ok(res) => {
            stages.push(AiCommandStage {
                stage: "Polish".into(),
                status: "done".into(),
                detail: format!(
                    "Committed r{} (errors={}, warns={})",
                    res.revision, res.lint_summary.error_count, res.lint_summary.warn_count
                ),
            });
            AiCommandResponse {
                status: "applied".into(),
                summary: res.summary,
                stages,
                revision: res.revision,
                affected_node_ids: res.affected_node_ids,
                locked_node_ids: vec![],
                relocked_node_ids: res.relocked_node_ids,
                pending_ops: vec![],
                lint_error_count: Some(res.lint_summary.error_count),
                message: None,
            }
        }
        Err(PatchError::LockedSubtree {
            locked_node_ids, ..
        }) => {
            stages.push(AiCommandStage {
                stage: "Polish".into(),
                status: "waitingApproval".into(),
                detail: format!("Intercepted lockedByHuman subtree: {:?}", locked_node_ids),
            });
            AiCommandResponse {
                status: "needsLockApproval".into(),
                summary,
                stages,
                revision: rev,
                affected_node_ids: vec![],
                locked_node_ids,
                relocked_node_ids: vec![],
                pending_ops: ops,
                lint_error_count: Some(engine.lint().error_count),
                message: Some("Target subtree is locked by human designer; approve to apply & auto-relock.".into()),
            }
        }
        Err(e) => {
            stages.push(AiCommandStage {
                stage: "Polish".into(),
                status: "error".into(),
                detail: e.to_string(),
            });
            AiCommandResponse {
                status: "error".into(),
                summary,
                stages,
                revision: rev,
                affected_node_ids: vec![],
                locked_node_ids: vec![],
                relocked_node_ids: vec![],
                pending_ops: vec![],
                lint_error_count: Some(engine.lint().error_count),
                message: Some(e.to_string()),
            }
        }
    }
}

fn plan_deterministic_ops(
    engine: &DesignEngine,
    req: &AiCommandRequest,
    lower: &str,
) -> (Vec<PatchOp>, String) {
    let doc = engine.document();
    let suffix = doc.revision + 1;
    let target_mention = req
        .mentioned_node_ids
        .first()
        .or(req.selected_node_id.as_ref())
        .cloned();

    // 1. Design System / Reference URL synthesis (check BEFORE theme/selected-node fallbacks)
    if lower.contains("design system")
        || lower.contains("设计系统")
        || lower.contains("设计规范")
        || lower.contains("仿照")
        || lower.contains("http://")
        || lower.contains("https://")
    {
        return plan_design_system_ops(doc, &req.prompt, &lower, suffix);
    }

    // 2. Theme switch
    if lower.contains("暗色") || lower.contains("dark") {
        return (
            vec![PatchOp::UpdateTheme {
                theme: ThemeMode::Dark,
            }],
            "Switch Design Tokens to Dark Theme".into(),
        );
    }
    if lower.contains("亮色") || lower.contains("浅色") || lower.contains("light") {
        return (
            vec![PatchOp::UpdateTheme {
                theme: ThemeMode::Light,
            }],
            "Switch Design Tokens to Light Theme".into(),
        );
    }

    // 3. Auto-heal request
    if lower.contains("修复") || lower.contains("heal") || lower.contains("fix") {
        return (vec![], "Run Linter Auto-Heal".into());
    }

    // 4. Deliberate lint-test injection (contrast + fixed-height truncation)
    if lower.contains("压测") || lower.contains("测试linter") || lower.contains("长文案") || lower.contains("lint") || lower.contains("inject") {
        let parent = if doc.nodes.contains_key("main_col") {
            "main_col".to_string()
        } else {
            doc.root_screen_ids.first().cloned().unwrap_or_default()
        };
        let nid = format!("ai_stress_{suffix}");
        return (
            vec![PatchOp::AddNode {
                parent_id: parent,
                slot: None,
                index: Some(1),
                node: DesignNode {
                    id: nid,
                    name: "LongCopyStressText".into(),
                    semantic_role: SemanticRole::Paragraph,
                    locked_by_human: false,
                    shared_id: None,
                    layout: LayoutStyle {
                        width: SizingConstraint::Fixed(240.0),
                        height: SizingConstraint::Fixed(18.0),
                        padding: PaddingTokens::uniform("$space.2"),
                        ..Default::default()
                    },
                    surface: SurfaceStyle {
                        background_token: Some("$color.brand.primary".into()),
                        radius_token: Some("$radius.md".into()),
                        ..Default::default()
                    },
                    interaction: None,
                    kind: NodeKind::Text {
                        content: "超长测试文案与低对比度注入：用于验证 Linter Set-of-Mark 红框标注与一键自愈闭环能力。".into(),
                        typography_token: "$type.body.md".into(),
                        color_token: "$color.text.muted".into(),
                        max_lines: None,
                        align: None,
                    },
                },
            }],
            "Inject long-copy & low-contrast node for Linter demo".into(),
        );
    }

    // 5. Locked subtree edit trigger (Navbar or mentioned locked node)
    if lower.contains("导航") || lower.contains("navbar") || lower.contains("锁定") || lower.contains("lock") {
        let locked_target = target_mention
            .clone()
            .filter(|id| doc.locked_ancestor_of(id).is_some())
            .or_else(|| {
                if doc.nodes.contains_key("desktop_navbar") {
                    Some("desktop_navbar".to_string())
                } else {
                    None
                }
            });
        if let Some(tid) = locked_target {
            if let Some(n) = doc.nodes.get(&tid) {
                if let NodeKind::ComponentInstance {
                    component,
                    variant,
                    mut props,
                    slots,
                } = n.kind.clone()
                {
                    props.insert(
                        "brandTitle".into(),
                        serde_json::json!(format!("Codesign Studio v1.{suffix}")),
                    );
                    return (
                        vec![PatchOp::UpdateNode {
                            node_id: tid,
                            name: None,
                            semantic_role: None,
                            shared_id: None,
                            layout: None,
                            surface: None,
                            interaction: None,
                            kind: Some(NodeKind::ComponentInstance {
                                component,
                                variant,
                                props,
                                slots,
                            }),
                        }],
                        "Update Navbar brand title".into(),
                    );
                }
            }
        }
    }

    // 6. Add AlertBanner or Card or StatCard
    if lower.contains("banner") || lower.contains("横幅") || lower.contains("alert") || lower.contains("提示") {
        let parent = if doc.nodes.contains_key("main_col") {
            "main_col".to_string()
        } else {
            doc.root_screen_ids.first().cloned().unwrap_or_default()
        };
        let nid = format!("ai_alert_{suffix}");
        return (
            vec![PatchOp::AddNode {
                parent_id: parent,
                slot: None,
                index: Some(0),
                node: DesignNode {
                    id: nid,
                    name: "AI Alert Banner".into(),
                    semantic_role: SemanticRole::Section,
                    locked_by_human: false,
                    shared_id: None,
                    layout: LayoutStyle {
                        width: SizingConstraint::Fill,
                        ..Default::default()
                    },
                    surface: SurfaceStyle {
                        radius_token: Some("$radius.md".into()),
                        ..Default::default()
                    },
                    interaction: None,
                    kind: NodeKind::ComponentInstance {
                        component: "AlertBanner".into(),
                        variant: "success".into(),
                        props: BTreeMap::from([
                            ("title".into(), serde_json::json!("AI Patch Applied Atomically")),
                            ("description".into(), serde_json::json!(req.prompt.clone())),
                        ]),
                        slots: BTreeMap::new(),
                    },
                },
            }],
            format!("Add AlertBanner: {}", req.prompt),
        );
    }

    if lower.contains("铃铛") || lower.contains("动效") || lower.contains("bell") || lower.contains("vector") || lower.contains("spinner") {
        let parent = if doc.nodes.contains_key("hero_row") {
            "hero_row".to_string()
        } else {
            doc.root_screen_ids.first().cloned().unwrap_or_default()
        };
        let nid = format!("ai_vec_{suffix}");
        return (
            vec![PatchOp::AddNode {
                parent_id: parent,
                slot: None,
                index: None,
                node: DesignNode {
                    id: nid,
                    name: "AnimatedSpinnerRig".into(),
                    semantic_role: SemanticRole::Generic,
                    locked_by_human: false,
                    shared_id: None,
                    layout: LayoutStyle::default(),
                    surface: SurfaceStyle::default(),
                    interaction: None,
                    kind: NodeKind::Vector {
                        asset_key: "$vector.spinner".into(),
                        size: 24.0,
                        color_token: Some("$color.brand.primary".into()),
                    },
                },
            }],
            "Add animated $vector.spinner rig".into(),
        );
    }

    // Only update an existing Text node if explicitly @mentioned or explicitly asked to edit text
    let explicit_text_edit = !req.mentioned_node_ids.is_empty()
        || lower.contains("修改文字")
        || lower.contains("文案改为")
        || lower.contains("change text")
        || lower.contains("change heading")
        || lower.contains("rename");
    if explicit_text_edit {
        if let Some(tid) = target_mention {
            if let Some(n) = doc.nodes.get(&tid) {
                if let NodeKind::Text {
                    typography_token,
                    color_token,
                    max_lines,
                    align,
                    ..
                } = &n.kind
                {
                    return (
                        vec![PatchOp::UpdateNode {
                            node_id: tid.clone(),
                            name: None,
                            semantic_role: None,
                            shared_id: None,
                            layout: None,
                            surface: None,
                            interaction: None,
                            kind: Some(NodeKind::Text {
                                content: req.prompt.clone(),
                                typography_token: typography_token.clone(),
                                color_token: color_token.clone(),
                                max_lines: *max_lines,
                                align: align.clone(),
                            }),
                        }],
                        format!("Update text on @{tid}"),
                    );
                }
            }
        }
    }

    let parent = if doc.nodes.contains_key("kpi_grid") {
        "kpi_grid".to_string()
    } else if doc.nodes.contains_key("main_col") {
        "main_col".to_string()
    } else {
        doc.root_screen_ids.first().cloned().unwrap_or_default()
    };
    let nid = format!("ai_stat_{suffix}");
    (
        vec![PatchOp::AddNode {
            parent_id: parent,
            slot: None,
            index: None,
            node: DesignNode {
                id: nid,
                name: format!("AI Metric #{suffix}"),
                semantic_role: SemanticRole::Card,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    width: SizingConstraint::Fill,
                    ..Default::default()
                },
                surface: SurfaceStyle {
                    background_token: Some("$color.surface.card".into()),
                    border_token: Some("$color.border.default".into()),
                    border_width: Some(1.0),
                    radius_token: Some("$radius.lg".into()),
                    shadow_token: Some("$shadow.sm".into()),
                    ..Default::default()
                },
                interaction: None,
                kind: NodeKind::ComponentInstance {
                    component: "StatCard".into(),
                    variant: "highlighted".into(),
                    props: BTreeMap::from([
                        ("label".into(), serde_json::json!("AI Generated KPI")),
                        ("value".into(), serde_json::json!("99.4%")),
                        ("delta".into(), serde_json::json!("+4.1%")),
                        ("deltaTrend".into(), serde_json::json!("up")),
                        ("icon".into(), serde_json::json!("$icon.sparkle")),
                    ]),
                    slots: BTreeMap::new(),
                },
            },
        }],
        format!("AI Command: {}", req.prompt),
    )
}

fn plan_design_system_ops(
    doc: &DesignDocument,
    prompt: &str,
    lower: &str,
    suffix: u64,
) -> (Vec<PatchOp>, String) {
    let ref_url = prompt
        .split_whitespace()
        .find(|w| w.starts_with("http://") || w.starts_with("https://"))
        .unwrap_or("https://wpriverthemes.com/HTML/aigocy/index.html");
    let is_aigocy = lower.contains("aigocy") || lower.contains("agency") || lower.contains("dark");
    let brand_label = if is_aigocy {
        "Aigocy AI Agency · Design System"
    } else {
        "Codesign · Design System"
    };

    let mut ops: Vec<PatchOp> = Vec::new();
    if is_aigocy && doc.theme != ThemeMode::Dark {
        ops.push(PatchOp::UpdateTheme {
            theme: ThemeMode::Dark,
        });
    }

    // Inject a dedicated Design System Showcase section into main_col (or root screen)
    // so existing locked nodes remain untouched and responsive/export AST includes the full spec.
    let parent = if doc.nodes.contains_key("main_col") {
        "main_col".to_string()
    } else {
        doc.root_screen_ids.first().cloned().unwrap_or_default()
    };

    let root_id = format!("ds_showcase_{suffix}");
    let header_id = format!("ds_header_{suffix}");
    let title_id = format!("ds_title_{suffix}");
    let sub_id = format!("ds_sub_{suffix}");
    let badge_row_id = format!("ds_badges_{suffix}");
    let badge_1_id = format!("ds_badge_theme_{suffix}");
    let badge_2_id = format!("ds_badge_wcag_{suffix}");
    let badge_3_id = format!("ds_badge_grid_{suffix}");
    let palette_grid_id = format!("ds_palette_grid_{suffix}");
    let pal_1_id = format!("ds_pal_canvas_{suffix}");
    let pal_2_id = format!("ds_pal_surface_{suffix}");
    let pal_3_id = format!("ds_pal_brand_{suffix}");
    let pal_4_id = format!("ds_pal_type_{suffix}");
    let table_id = format!("ds_token_table_{suffix}");

    ops.push(PatchOp::AddNode {
        parent_id: parent,
        slot: None,
        index: Some(0),
        node: DesignNode {
            id: root_id.clone(),
            name: brand_label.to_string(),
            semantic_role: SemanticRole::Section,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Column,
                width: SizingConstraint::Fill,
                gap_token: "$space.4".into(),
                padding: PaddingTokens::uniform("$space.6"),
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.surface.card".into()),
                border_token: Some("$color.border.default".into()),
                border_width: Some(1.0),
                radius_token: Some("$radius.lg".into()),
                shadow_token: Some("$shadow.md".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::Container {
                children: vec![],
            },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: root_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: header_id.clone(),
            name: "DS Header".into(),
            semantic_role: SemanticRole::Header,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Column,
                width: SizingConstraint::Fill,
                gap_token: "$space.2".into(),
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Container {
                children: vec![],
            },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: header_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: title_id,
            name: "DS Title".into(),
            semantic_role: SemanticRole::H2,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                width: SizingConstraint::Fill,
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Text {
                content: brand_label.to_string(),
                typography_token: "$type.heading.lg".into(),
                color_token: "$color.text.primary".into(),
                max_lines: None,
                align: None,
            },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: header_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: sub_id,
            name: "DS Reference Subtitle".into(),
            semantic_role: SemanticRole::Paragraph,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                width: SizingConstraint::Fill,
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Text {
                content: format!(
                    "Reference: {ref_url} · Dark-first AI Agency tokens, 4px grid ($space.0..16), 1.25 type scale & WCAG AA contrast."
                ),
                typography_token: "$type.body.md".into(),
                color_token: "$color.text.secondary".into(),
                max_lines: None,
                align: None,
            },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: header_id,
        slot: None,
        index: None,
        node: DesignNode {
            id: badge_row_id.clone(),
            name: "DS Token Badges".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Row,
                wrap: true,
                width: SizingConstraint::Fill,
                gap_token: "$space.2".into(),
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Container {
                children: vec![],
            },
        },
    });

    for (bid, label, variant) in [
        (badge_1_id, "Dark AI Agency Theme", "info"),
        (badge_2_id, "WCAG AA >= 6.5:1", "success"),
        (badge_3_id, "4px Grid · 1.25 Scale", "warning"),
    ] {
        ops.push(PatchOp::AddNode {
            parent_id: badge_row_id.clone(),
            slot: None,
            index: None,
            node: DesignNode {
                id: bid,
                name: label.into(),
                semantic_role: SemanticRole::Generic,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle::default(),
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::ComponentInstance {
                    component: "Badge".into(),
                    variant: variant.into(),
                    props: BTreeMap::from([
                        ("label".into(), serde_json::json!(label)),
                        ("dot".into(), serde_json::json!(true)),
                    ]),
                    slots: BTreeMap::new(),
                },
            },
        });
    }

    ops.push(PatchOp::AddNode {
        parent_id: root_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: palette_grid_id.clone(),
            name: "Color & Type Tokens Grid".into(),
            semantic_role: SemanticRole::Section,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Grid,
                grid_columns: Some(4),
                width: SizingConstraint::Fill,
                gap_token: "$space.3".into(),
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Container {
                children: vec![],
            },
        },
    });

    for (pid, lbl, val, delta, trend, var) in [
        (pal_1_id, "$color.bg.canvas", "#0B0F1A", "Dark Canvas", "flat", "default"),
        (pal_2_id, "$color.surface.card", "#111827", "Elevated Card", "up", "default"),
        (pal_3_id, "$color.brand.primary", "#3B82F6", "AI Accent", "up", "highlighted"),
        (pal_4_id, "$type.display.lg", "40px", "1.25 Scale", "up", "default"),
    ] {
        ops.push(PatchOp::AddNode {
            parent_id: palette_grid_id.clone(),
            slot: None,
            index: None,
            node: DesignNode {
                id: pid,
                name: lbl.into(),
                semantic_role: SemanticRole::Card,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    width: SizingConstraint::Fill,
                    ..Default::default()
                },
                surface: SurfaceStyle {
                    background_token: Some("$color.surface.subtle".into()),
                    border_token: Some("$color.border.default".into()),
                    border_width: Some(1.0),
                    radius_token: Some("$radius.md".into()),
                    ..Default::default()
                },
                interaction: None,
                kind: NodeKind::ComponentInstance {
                    component: "StatCard".into(),
                    variant: var.into(),
                    props: BTreeMap::from([
                        ("label".into(), serde_json::json!(lbl)),
                        ("value".into(), serde_json::json!(val)),
                        ("delta".into(), serde_json::json!(delta)),
                        ("deltaTrend".into(), serde_json::json!(trend)),
                    ]),
                    slots: BTreeMap::new(),
                },
            },
        });
    }

    ops.push(PatchOp::AddNode {
        parent_id: root_id,
        slot: None,
        index: None,
        node: DesignNode {
            id: table_id,
            name: "Design System Token Matrix".into(),
            semantic_role: SemanticRole::Section,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                width: SizingConstraint::Fill,
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.surface.subtle".into()),
                border_token: Some("$color.border.default".into()),
                border_width: Some(1.0),
                radius_token: Some("$radius.md".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "DataTable".into(),
                variant: "compact".into(),
                props: BTreeMap::from([
                    (
                        "columns".into(),
                        serde_json::json!(["Category", "Token", "Value (Dark)", "Contrast / Rule"]),
                    ),
                    (
                        "rows".into(),
                        serde_json::json!([
                            ["Color", "$color.text.primary", "#F8FAFC", "18.0:1 AAA on #0B0F1A"],
                            ["Color", "$color.brand.primary", "#3B82F6", "Primary CTA & Focus"],
                            ["Type", "$type.heading.lg", "28px / 700", "1.25 Modular Scale"],
                            ["Space", "$space.4 / $space.6", "16px / 24px", "4px Grid Ladder"],
                            ["Motion", "$easing.spring.snappy", "stiff=380, damp=28", "GPU Composited Only"]
                        ]),
                    ),
                    ("striped".into(), serde_json::json!(true)),
                ]),
                slots: BTreeMap::new(),
            },
        },
    });

    (
        ops,
        format!("Generated Design System showcase (ref: {ref_url}) & exported tokens/DESIGN_SYSTEM.md"),
    )
}
