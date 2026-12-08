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
    let ref_source = prompt
        .split_whitespace()
        .find(|w| {
            w.starts_with("http://")
                || w.starts_with("https://")
                || w.ends_with(".zip")
                || w.contains("aigocy")
        })
        .unwrap_or("/home/antigravity/aigocy_assets.zip");

    let extracted = crate::css_extractor::extract_aigocy_or_css(ref_source);
    let is_aigocy = lower.contains("aigocy") || extracted.is_some();
    let brand_label = if is_aigocy {
        "Aigocy AI Agency · Extracted Design System"
    } else {
        "Codesign · Design System"
    };

    let mut ops: Vec<PatchOp> = Vec::new();
    let target_theme = match extracted.as_ref().map(|e| e.theme_mode.as_str()) {
        Some("light") => ThemeMode::Light,
        Some("dark") => ThemeMode::Dark,
        _ => {
            if lower.contains("dark") || lower.contains("暗色") {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            }
        }
    };
    if doc.theme != target_theme {
        ops.push(PatchOp::UpdateTheme {
            theme: target_theme,
        });
    }

    let (body_bg, surface_hex, brand_hex, text_pri_hex, font_name, btn_radius, presets_summary) =
        if let Some(ex) = &extracted {
            (
                ex.body_bg.clone(),
                ex.neutral_scale
                    .get("neutral-50")
                    .cloned()
                    .unwrap_or_else(|| "#FAFAFA".to_string()),
                ex.brand_primary.clone(),
                ex.text_primary.clone(),
                ex.primary_font.clone(),
                ex.button_radius.clone(),
                if ex.brand_presets.is_empty() {
                    "#FD3A25".to_string()
                } else {
                    format!("{} presets ({})", ex.brand_presets.len(), ex.brand_presets.join(", "))
                },
            )
        } else {
            (
                "#EDECEC".to_string(),
                "#FAFAFA".to_string(),
                "#FD3A25".to_string(),
                "#09090B".to_string(),
                "Urbanist, sans-serif".to_string(),
                "99px (Pill)".to_string(),
                "#FD3A25".to_string(),
            )
        };

    // Apply extracted Aigocy palette overrides across the entire engine (Canvas, SVG, Linter, Export)
    if is_aigocy {
        ops.push(PatchOp::SetTokenOverrides {
            overrides: BTreeMap::from([
                ("$color.bg.canvas".into(), body_bg.clone()),
                ("$color.surface.card".into(), "#FFFFFF".into()),
                ("$color.surface.subtle".into(), "#F4F4F5".into()),
                ("$color.surface.inverse".into(), "#111114".into()),
                ("$color.brand.primary".into(), brand_hex.clone()),
                ("$color.brand.soft".into(), "#FEE2E2".into()),
                ("$color.brand.text".into(), "#B91C1C".into()),
                ("$color.text.primary".into(), text_pri_hex.clone()),
                ("$color.text.secondary".into(), "#52525B".into()),
                ("$color.text.inverse".into(), "#FAFAFA".into()),
                ("$color.border.default".into(), "#E4E4E7".into()),
            ]),
        });
    }

    let parent = "__root__".to_string();
    let scr_id = format!("screen_aigocy_{suffix}");
    let hero_id = format!("ag_hero_{suffix}");
    let nav_id = format!("ag_nav_{suffix}");
    let badge_id = format!("ag_badge_{suffix}");
    let h1_id = format!("ag_h1_{suffix}");
    let sub_id = format!("ag_sub_{suffix}");
    let ctas_id = format!("ag_ctas_{suffix}");
    let cta1_id = format!("ag_cta1_{suffix}");
    let cta2_id = format!("ag_cta2_{suffix}");
    let bento_id = format!("ag_bento_{suffix}");
    let dark_id = format!("ag_dark_{suffix}");
    let dark_badge_id = format!("ag_dark_badge_{suffix}");
    let dark_h2_id = format!("ag_dark_h2_{suffix}");
    let dark_cta_id = format!("ag_dark_cta_{suffix}");
    let right_col_id = format!("ag_right_col_{suffix}");
    let quote_card_id = format!("ag_quote_card_{suffix}");
    let quote_img_id = format!("ag_quote_img_{suffix}");
    let quote_txt_id = format!("ag_quote_txt_{suffix}");
    let srv_img_id = format!("ag_srv_img_{suffix}");

    // 2. Standalone Aigocy Desktop Screen (1440px, #EDECEC)
    ops.push(PatchOp::AddNode {
        parent_id: parent,
        slot: None,
        index: Some(0),
        node: DesignNode {
            id: scr_id.clone(),
            name: "Aigocy Landing & Design System (1440px)".into(),
            semantic_role: SemanticRole::Main,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Column,
                width: SizingConstraint::Fixed(1440.0),
                gap_token: "$space.6".into(),
                padding: PaddingTokens::uniform("$space.6"),
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.bg.canvas".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::Screen {
                viewport: ViewportPreset::Desktop,
                width: 1440.0,
                min_height: 900.0,
                responsive_group: None,
                children: vec![],
            },
        },
    });

    // 3. Hero Section with real hero-1.jpg background
    ops.push(PatchOp::AddNode {
        parent_id: scr_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: hero_id.clone(),
            name: "Aigocy Hero Section".into(),
            semantic_role: SemanticRole::Header,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                width: SizingConstraint::Fill,
                gap_token: "$space.5".into(),
                padding: PaddingTokens::uniform("$space.10"),
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.surface.card".into()),
                background_image: Some("/assets/images/section/hero-1.jpg".into()),
                radius_token: Some("$radius.xl".into()),
                shadow_token: Some("$shadow.md".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::Container { children: vec![] },
        },
    });

    // 4. Floating Pill Navbar
    ops.push(PatchOp::AddNode {
        parent_id: hero_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: nav_id,
            name: "Floating Pill Navbar".into(),
            semantic_role: SemanticRole::Nav,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                width: SizingConstraint::Fill,
                height: SizingConstraint::Fixed(64.0),
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.surface.card".into()),
                radius_token: Some("$radius.full".into()),
                shadow_token: Some("$shadow.sm".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "Navbar".into(),
                variant: "solid".into(),
                props: BTreeMap::from([
                    ("brandTitle".into(), serde_json::json!("Aigocy · Home · About · Services · Works · Contact")),
                    ("sticky".into(), serde_json::json!(false)),
                ]),
                slots: BTreeMap::new(),
            },
        },
    });

    // 5. AI-Driven Agency Badge
    ops.push(PatchOp::AddNode {
        parent_id: hero_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: badge_id,
            name: "AI-Driven Agency Badge".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle::default(),
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "Badge".into(),
                variant: "danger".into(),
                props: BTreeMap::from([
                    ("label".into(), serde_json::json!("AI-Driven Agency")),
                    ("dot".into(), serde_json::json!(true)),
                ]),
                slots: BTreeMap::new(),
            },
        },
    });

    // 6. 64px Editorial Display XL Headline
    ops.push(PatchOp::AddNode {
        parent_id: hero_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: h1_id,
            name: "Your AI Sprint Team on Demand".into(),
            semantic_role: SemanticRole::H1,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                width: SizingConstraint::Fill,
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Text {
                content: "Your AI Sprint Team on Demand".into(),
                typography_token: "$type.display.xl".into(),
                color_token: "$color.text.primary".into(),
                max_lines: None,
                align: Some("center".into()),
            },
        },
    });

    // 7. Hero Subtitle
    ops.push(PatchOp::AddNode {
        parent_id: hero_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: sub_id,
            name: "Hero Subtitle".into(),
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
                content: "From discovery to deployment, we plug into your stack to prototype, validate, and launch AI experiences your users actually love.".into(),
                typography_token: "$type.body.lg".into(),
                color_token: "$color.text.secondary".into(),
                max_lines: None,
                align: Some("center".into()),
            },
        },
    });

    // 8-10. Dual Pill CTAs
    ops.push(PatchOp::AddNode {
        parent_id: hero_id,
        slot: None,
        index: None,
        node: DesignNode {
            id: ctas_id.clone(),
            name: "Hero CTAs".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                gap_token: "$space.3".into(),
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Container { children: vec![] },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: ctas_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: cta1_id,
            name: "Explore Services".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle::default(),
            surface: SurfaceStyle {
                background_token: Some("$color.surface.inverse".into()),
                radius_token: Some("$radius.full".into()),
                shadow_token: Some("$shadow.tactile".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "Button".into(),
                variant: "primary".into(),
                props: BTreeMap::from([
                    ("label".into(), serde_json::json!("Explore Services")),
                    ("size".into(), serde_json::json!("lg")),
                ]),
                slots: BTreeMap::new(),
            },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: ctas_id,
        slot: None,
        index: None,
        node: DesignNode {
            id: cta2_id,
            name: "View Pricing Plans".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle::default(),
            surface: SurfaceStyle {
                radius_token: Some("$radius.full".into()),
                shadow_token: Some("$shadow.tactile".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "Button".into(),
                variant: "secondary".into(),
                props: BTreeMap::from([
                    ("label".into(), serde_json::json!("View Pricing Plans")),
                    ("size".into(), serde_json::json!("lg")),
                ]),
                slots: BTreeMap::new(),
            },
        },
    });

    // 11. 2-Column Bento Section (About + Services Visuals)
    ops.push(PatchOp::AddNode {
        parent_id: scr_id,
        slot: None,
        index: None,
        node: DesignNode {
            id: bento_id.clone(),
            name: "Aigocy About & Services Bento".into(),
            semantic_role: SemanticRole::Section,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Grid,
                grid_columns: Some(2),
                width: SizingConstraint::Fill,
                gap_token: "$space.5".into(),
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Container { children: vec![] },
        },
    });

    // 12-15. Left Obsidian Dark Bento Card with earth.png
    ops.push(PatchOp::AddNode {
        parent_id: bento_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: dark_id.clone(),
            name: "Obsidian Globe Card".into(),
            semantic_role: SemanticRole::Card,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Start,
                width: SizingConstraint::Fill,
                height: SizingConstraint::Fixed(420.0),
                gap_token: "$space.4".into(),
                padding: PaddingTokens::uniform("$space.8"),
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.surface.inverse".into()),
                background_image: Some("/assets/images/item/earth.png".into()),
                radius_token: Some("$radius.xl".into()),
                shadow_token: Some("$shadow.lg".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::Container { children: vec![] },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: dark_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: dark_badge_id,
            name: "Worldwide Badge".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle::default(),
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "Badge".into(),
                variant: "danger".into(),
                props: BTreeMap::from([
                    ("label".into(), serde_json::json!("Available for worldwide project")),
                    ("dot".into(), serde_json::json!(true)),
                ]),
                slots: BTreeMap::new(),
            },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: dark_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: dark_h2_id,
            name: "Based in Montreal".into(),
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
                content: "Based in Montreal, Canada".into(),
                typography_token: "$type.heading.lg".into(),
                color_token: "$color.text.inverse".into(),
                max_lines: None,
                align: Some("center".into()),
            },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: dark_id,
        slot: None,
        index: None,
        node: DesignNode {
            id: dark_cta_id,
            name: "Start a Project".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle::default(),
            surface: SurfaceStyle {
                background_token: Some("$color.surface.inverse".into()),
                radius_token: Some("$radius.full".into()),
                shadow_token: Some("$shadow.tactile".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "Button".into(),
                variant: "primary".into(),
                props: BTreeMap::from([
                    ("label".into(), serde_json::json!("Start a Project")),
                    ("size".into(), serde_json::json!("lg")),
                ]),
                slots: BTreeMap::new(),
            },
        },
    });

    // 16-20. Right Stack: Quote Card (with quotes-1.jpg portrait) + Service Visual (service-1.jpg)
    ops.push(PatchOp::AddNode {
        parent_id: bento_id,
        slot: None,
        index: None,
        node: DesignNode {
            id: right_col_id.clone(),
            name: "Right Bento Stack".into(),
            semantic_role: SemanticRole::Section,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Column,
                width: SizingConstraint::Fill,
                gap_token: "$space.4".into(),
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Container { children: vec![] },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: right_col_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: quote_card_id.clone(),
            name: "Design Lead Quote Card".into(),
            semantic_role: SemanticRole::Card,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                width: SizingConstraint::Fill,
                gap_token: "$space.5".into(),
                padding: PaddingTokens::uniform("$space.5"),
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.surface.card".into()),
                border_token: Some("$color.border.default".into()),
                border_width: Some(1.0),
                radius_token: Some("$radius.xl".into()),
                shadow_token: Some("$shadow.md".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::Container { children: vec![] },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: quote_card_id.clone(),
        slot: None,
        index: None,
        node: DesignNode {
            id: quote_img_id,
            name: "Ava Collins Portrait".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                width: SizingConstraint::Fixed(110.0),
                height: SizingConstraint::Fixed(130.0),
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Media {
                media_kind: MediaKind::Image,
                aspect_ratio: MediaAspectRatio::Ratio1x1,
                alt: "Ava Collins".into(),
                src: Some("/assets/images/section/quotes-1.jpg".into()),
                initials: None,
                accent_token: Some("$color.brand.primary".into()),
                radius_token: Some("$radius.lg".into()),
            },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: quote_card_id,
        slot: None,
        index: None,
        node: DesignNode {
            id: quote_txt_id,
            name: "Quote Copy".into(),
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
                content: "Good AI feels obvious - because the hard work is hidden.  — Ava Collins | Aigocy Design Lead".into(),
                typography_token: "$type.heading.sm".into(),
                color_token: "$color.text.primary".into(),
                max_lines: None,
                align: None,
            },
        },
    });

    ops.push(PatchOp::AddNode {
        parent_id: right_col_id,
        slot: None,
        index: None,
        node: DesignNode {
            id: srv_img_id,
            name: "AI Services Hardware Visual".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                width: SizingConstraint::Fill,
                height: SizingConstraint::Fixed(230.0),
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Media {
                media_kind: MediaKind::Image,
                aspect_ratio: MediaAspectRatio::Ratio16x9,
                alt: "End-to-End AI Services".into(),
                src: Some("/assets/images/section/service-1.jpg".into()),
                initials: None,
                accent_token: None,
                radius_token: Some("$radius.xl".into()),
            },
        },
    });

    let _ = (brand_label, surface_hex, text_pri_hex, btn_radius, presets_summary);
    (
        ops,
        format!("Replicated Aigocy Design System & Visuals ({ref_source}) -> {brand_hex} / {body_bg} / {font_name}"),
    )
}
