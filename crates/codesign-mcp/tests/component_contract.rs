use codesign_engine::{build_starter_document, DesignEngine};
use codesign_exporter::compile_react_tailwind;
use codesign_ir::{
    global_registry, prim_container, prim_text, register_component_plugin, search_components,
    validate_node_semantics, ComponentCategory, ComponentPack, ComponentPlugin, ComponentSpec,
    DesignDocument, DesignNode, ExpandedPrimitiveTree, FlexDirection, LayoutMode, LayoutStyle,
    LinterMeta, NodeKind, PropKind, PropSpec, SemanticRole, SizingConstraint, SurfaceStyle,
    ThemeMode, ViewportPreset,
};
use codesign_layout::solve_layout;
use codesign_linter::{lint_document, LintSeverity};
use codesign_mcp::{handle_mcp_request, JsonRpcRequest};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

fn build_single_component_doc(
    node: DesignNode,
    theme: ThemeMode,
    viewport: ViewportPreset,
) -> DesignDocument {
    let mut doc = DesignDocument {
        id: "contract_doc".to_string(),
        name: "Contract Test Document".to_string(),
        version: "0.1.0".to_string(),
        revision: 1,
        theme,
        token_overrides: BTreeMap::new(),
        root_screen_ids: vec!["test_screen".to_string()],
        nodes: BTreeMap::new(),
        motion: Default::default(),
    };
    let width_px = match viewport {
        ViewportPreset::Mobile => 390.0,
        ViewportPreset::Tablet => 768.0,
        ViewportPreset::Desktop => 1440.0,
    };
    let nid = node.id.clone();
    doc.nodes.insert(nid.clone(), node);
    doc.nodes.insert(
        "test_screen".to_string(),
        DesignNode {
            id: "test_screen".to_string(),
            name: "Contract Test Screen".to_string(),
            semantic_role: SemanticRole::Screen,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Column,
                padding: codesign_ir::PaddingTokens::uniform("$space.4"),
                width: SizingConstraint::Fill,
                height: SizingConstraint::Hug,
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.bg.canvas".to_string()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::Screen {
                viewport,
                width: width_px,
                min_height: 800.0,
                responsive_group: None,
                children: vec![nid],
            },
        },
    );
    doc
}

#[test]
fn contract_1_all_plugins_example_schema_and_semantics() {
    // Scope the registry read guard tightly: the RwLock is writer-preferring, so
    // holding a guard across a nested registry read deadlocks against a queued
    // writer (see `global_registry`).
    let plugins = global_registry().read().unwrap().all_plugins();
    assert!(
        plugins.len() >= 19,
        "Expected at least 15 core + 4 dashboard = 19 plugins, got {}",
        plugins.len()
    );

    for plugin in plugins {
        let ex = plugin.example_node();
        let doc = build_single_component_doc(ex.clone(), ThemeMode::Light, ViewportPreset::Desktop);
        let mut issues = Vec::new();
        validate_node_semantics(&doc, &ex, &mut issues);
        assert!(
            issues.is_empty(),
            "Plugin '{}' example_node failed validate_node_semantics: {:?}",
            plugin.name(),
            issues
        );
    }
}

#[test]
fn contract_2_full_matrix_variants_themes_breakpoints_zero_lint_errors() {
    // Scope the registry read guard tightly: the RwLock is writer-preferring, so
    // holding a guard across a nested registry read deadlocks against a queued
    // writer (see `global_registry`).
    let plugins = global_registry().read().unwrap().all_plugins();

    for plugin in plugins {
        let spec = plugin.spec();
        for &variant in spec.variants {
            for theme in [ThemeMode::Light, ThemeMode::Dark] {
                for viewport in [
                    ViewportPreset::Mobile,
                    ViewportPreset::Tablet,
                    ViewportPreset::Desktop,
                ] {
                    let mut node = plugin.example_node();
                    if let NodeKind::ComponentInstance {
                        variant: ref mut v,
                        props: ref mut p,
                        ..
                    } = node.kind
                    {
                        *v = variant.to_string();
                        if matches!(plugin.name(), "Button" | "IconButton")
                            && viewport.is_mobile()
                        {
                            p.insert("size".to_string(), json!("lg"));
                        } else if plugin.name() == "ModalDialog" && viewport.is_mobile() {
                            p.insert("width".to_string(), json!(320));
                        }
                    }
                    let doc = build_single_component_doc(node, theme, viewport);
                    let layout = solve_layout(&doc);
                    let lint = lint_document(&doc, &layout, None, LintSeverity::Error);
                    assert_eq!(
                        lint.error_count,
                        0,
                        "Matrix failure for {} (variant={}, theme={:?}, viewport={:?}): {:?}",
                        plugin.name(),
                        variant,
                        theme,
                        viewport,
                        lint.issues
                    );
                }
            }
        }
    }
}

#[test]
fn contract_3_react_tailwind_export_valid_for_all_plugins() {
    // Scope the registry read guard tightly: the RwLock is writer-preferring, so
    // holding a guard across a nested registry read deadlocks against a queued
    // writer (see `global_registry`).
    let plugins = global_registry().read().unwrap().all_plugins();

    for plugin in plugins {
        let node = plugin.example_node();
        let doc = build_single_component_doc(node, ThemeMode::Light, ViewportPreset::Desktop);
        let layout = solve_layout(&doc);
        let files = compile_react_tailwind(&doc, &layout);
        assert!(!files.is_empty(), "No files exported for {}", plugin.name());

        let expected_path = format!("components/ui/{}.tsx", plugin.name());
        let comp_file = files
            .iter()
            .find(|f| f.path == expected_path)
            .unwrap_or_else(|| panic!("Missing exported component file {expected_path}"));

        assert!(
            comp_file.content.contains("import React"),
            "Missing React import in {expected_path}"
        );
        for unresolved in ["$color.", "$space.", "$radius.", "$type."] {
            assert!(
                !comp_file.content.contains(unresolved),
                "Unresolved token '{unresolved}' in {expected_path}"
            );
        }
        let open_braces = comp_file.content.matches('{').count();
        let close_braces = comp_file.content.matches('}').count();
        assert_eq!(
            open_braces, close_braces,
            "Unbalanced braces in {expected_path}"
        );
    }
}

#[test]
fn contract_4_search_accuracy_top3_100_percent() {
    let queries = [
        ("分页", "Pagination"),
        ("步骤条", "Stepper"),
        ("筛选", "FilterBar"),
        ("进度条", "ProgressBar"),
        ("按钮", "Button"),
        ("表格", "DataTable"),
        ("弹窗", "ModalDialog"),
        ("pagination", "Pagination"),
        ("stepper", "Stepper"),
        ("filter", "FilterBar"),
    ];

    for (query, expected_name) in queries {
        let matches = search_components(query, None, 5);
        let top3: Vec<&str> = matches.iter().take(3).map(|m| m.name).collect();
        assert!(
            top3.contains(&expected_name),
            "Query '{query}' expected '{expected_name}' in Top 3, got: {:?}",
            top3
        );
    }
}

struct MetricSparkTilePlugin;

static METRIC_PROPS: &[PropSpec] = &[PropSpec {
    name: "title",
    kind: PropKind::String,
    required: true,
    enum_values: &[],
    min_len: Some(1),
    max_len: Some(48),
    description: "Metric tile title",
}];

impl ComponentPlugin for MetricSparkTilePlugin {
    fn name(&self) -> &'static str {
        "MetricSparkTile"
    }

    fn pack(&self) -> ComponentPack {
        ComponentPack::Dashboard
    }

    fn tags(&self) -> &'static [&'static str] {
        &["sparkline", "metric", "tile"]
    }

    fn when_to_use(&self) -> &'static str {
        "Compact metric sparkline tile for dashboards."
    }

    fn spec(&self) -> ComponentSpec {
        ComponentSpec {
            name: "MetricSparkTile",
            category: ComponentCategory::DataDisplay,
            variants: &["default"],
            default_variant: "default",
            props: METRIC_PROPS,
            slots: &[],
            interactive: false,
            compact_signature: "MetricSparkTile(default; props: title)",
            example_props_json: r#"{"title":"Latency p99"}"#,
        }
    }

    fn linter_meta(&self) -> LinterMeta {
        LinterMeta::default()
    }

    fn example_node(&self) -> DesignNode {
        let mut props = BTreeMap::new();
        props.insert("title".to_string(), json!("Latency p99"));
        DesignNode {
            id: "ex_metricspark".to_string(),
            name: "MetricSparkTile".to_string(),
            semantic_role: SemanticRole::Card,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Column,
                width: SizingConstraint::Fill,
                height: SizingConstraint::Hug,
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.surface.card".to_string()),
                border_token: Some("$color.border.default".to_string()),
                border_width: Some(1.0),
                radius_token: Some("$radius.md".to_string()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "MetricSparkTile".to_string(),
                variant: "default".to_string(),
                props,
                slots: BTreeMap::new(),
            },
        }
    }

    fn expand_to_primitives(
        &self,
        instance: &DesignNode,
        _doc: &DesignDocument,
    ) -> ExpandedPrimitiveTree {
        let mut nodes = BTreeMap::new();
        let root_id = format!("{}__exp", instance.id);
        let txt_id = format!("{root_id}__title");
        nodes.insert(
            txt_id.clone(),
            prim_text(
                txt_id.clone(),
                "Title",
                "Latency p99",
                "$type.body.md",
                "$color.text.primary",
            ),
        );
        nodes.insert(
            root_id.clone(),
            prim_container(
                root_id.clone(),
                instance.name.clone(),
                instance.layout.clone(),
                instance.surface.clone(),
                vec![txt_id],
            ),
        );
        ExpandedPrimitiveTree { root_id, nodes }
    }
}

#[test]
fn acceptance_zero_coupling_dynamic_plugin_end_to_end() {
    let _ = register_component_plugin(Arc::new(MetricSparkTilePlugin));

    let mut engine = DesignEngine::new(build_starter_document());
    let rev = engine.document().revision;
    let patch_call = handle_mcp_request(
        &mut engine,
        JsonRpcRequest {
            jsonrpc: Some("2.0".into()),
            id: Some(json!(101)),
            method: "tools/call".into(),
            params: json!({
                "name": "apply_patch",
                "arguments": {
                    "baseRevision": rev,
                    "summary": "Insert dynamically registered MetricSparkTile",
                    "ops": [{
                        "op": "addNode",
                        "parentId": "main_col",
                        "node": {
                            "id": "dyn_spark_tile",
                            "name": "Spark Tile",
                            "semanticRole": "card",
                            "layout": { "width": { "mode": "fill" }, "height": { "mode": "hug" } },
                            "surface": {
                                "backgroundToken": "$color.surface.card",
                                "borderToken": "$color.border.default",
                                "borderWidth": 1.0,
                                "radiusToken": "$radius.md"
                            },
                            "kind": {
                                "type": "componentInstance",
                                "component": "MetricSparkTile",
                                "variant": "default",
                                "props": { "title": "Latency p99" },
                                "slots": {}
                            }
                        }
                    }]
                }
            }),
        },
    )
    .unwrap();
    let res = patch_call.response.result.unwrap();
    assert_eq!(res["isError"], false, "apply_patch failed: {res}");
    assert_eq!(engine.lint().error_count, 0);

    let files = compile_react_tailwind(engine.document(), engine.layout());
    assert!(files.iter().any(|f| f.path == "components/ui/MetricSparkTile.tsx"));
}

#[test]
fn acceptance_mcp_search_then_insert_stepper_and_pagination_zero_errors() {
    let mut engine = DesignEngine::new(build_starter_document());

    // 1. search_components({ query: "步骤条" })
    let search_call = handle_mcp_request(
        &mut engine,
        JsonRpcRequest {
            jsonrpc: Some("2.0".into()),
            id: Some(json!(201)),
            method: "tools/call".into(),
            params: json!({
                "name": "search_components",
                "arguments": { "query": "步骤条" }
            }),
        },
    )
    .unwrap();
    let search_res = search_call.response.result.unwrap();
    assert_eq!(search_res["isError"], false);
    let matches = search_res["structuredContent"]["matches"]
        .as_array()
        .unwrap();
    assert_eq!(matches[0]["name"], "Stepper");

    // 2. apply_patch inserting Stepper + Pagination
    let rev = engine.document().revision;
    let patch_call = handle_mcp_request(
        &mut engine,
        JsonRpcRequest {
            jsonrpc: Some("2.0".into()),
            id: Some(json!(202)),
            method: "tools/call".into(),
            params: json!({
                "name": "apply_patch",
                "arguments": {
                    "baseRevision": rev,
                    "summary": "Insert Stepper and Pagination from dashboard pack",
                    "ops": [
                        {
                            "op": "addNode",
                            "parentId": "main_col",
                            "node": {
                                "id": "dash_stepper",
                                "name": "Checkout Stepper",
                                "semanticRole": "nav",
                                "layout": { "width": { "mode": "fill" }, "height": { "mode": "hug" } },
                                "surface": {
                                    "backgroundToken": "$color.surface.card",
                                    "borderToken": "$color.border.default",
                                    "borderWidth": 1.0,
                                    "radiusToken": "$radius.md"
                                },
                                "kind": {
                                    "type": "componentInstance",
                                    "component": "Stepper",
                                    "variant": "default",
                                    "props": {
                                        "steps": [
                                            { "title": "Account", "status": "completed" },
                                            { "title": "Billing", "status": "current" },
                                            { "title": "Deploy", "status": "upcoming" }
                                        ],
                                        "direction": "horizontal"
                                    },
                                    "slots": {}
                                }
                            }
                        },
                        {
                            "op": "addNode",
                            "parentId": "main_col",
                            "node": {
                                "id": "dash_pagination",
                                "name": "Results Pagination",
                                "semanticRole": "nav",
                                "layout": { "width": { "mode": "fill" }, "height": { "mode": "hug" } },
                                "surface": {
                                    "backgroundToken": "$color.surface.card",
                                    "borderToken": "$color.border.default",
                                    "borderWidth": 1.0,
                                    "radiusToken": "$radius.md"
                                },
                                "kind": {
                                    "type": "componentInstance",
                                    "component": "Pagination",
                                    "variant": "default",
                                    "props": {
                                        "currentPage": 1,
                                        "totalPages": 10,
                                        "showPageSize": true,
                                        "size": "md"
                                    },
                                    "slots": {}
                                }
                            }
                        }
                    ]
                }
            }),
        },
    )
    .unwrap();
    let patch_res = patch_call.response.result.unwrap();
    assert_eq!(patch_res["isError"], false, "apply_patch failed: {patch_res}");

    // 3. validate_design -> 0 errors
    let val_call = handle_mcp_request(
        &mut engine,
        JsonRpcRequest {
            jsonrpc: Some("2.0".into()),
            id: Some(json!(203)),
            method: "tools/call".into(),
            params: json!({
                "name": "validate_design",
                "arguments": { "minSeverity": "error" }
            }),
        },
    )
    .unwrap();
    let val_res = val_call.response.result.unwrap();
    assert_eq!(
        val_res["structuredContent"]["errorCount"],
        0,
        "Expected 0 lint errors, got: {}",
        val_res["structuredContent"]
    );
}
