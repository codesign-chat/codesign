use codesign_ir::*;
use std::collections::BTreeMap;

fn node(
    id: &str,
    name: &str,
    role: SemanticRole,
    locked: bool,
    shared_id: Option<&str>,
    layout: LayoutStyle,
    surface: SurfaceStyle,
    interaction: Option<NodeInteraction>,
    kind: NodeKind,
) -> DesignNode {
    DesignNode {
        id: id.to_string(),
        name: name.to_string(),
        semantic_role: role,
        locked_by_human: locked,
        shared_id: shared_id.map(|s| s.to_string()),
        layout,
        surface,
        interaction,
        kind,
    }
}

fn button_interaction() -> NodeInteraction {
    NodeInteraction {
        states: BTreeMap::from([
            (
                InteractionState::Hover,
                StateStyleOverride {
                    background_token: Some("$color.brand.hover".into()),
                    scale: Some(1.02),
                    translate_y: Some(-1.0),
                    shadow_token: Some("$shadow.md".into()),
                    ..Default::default()
                },
            ),
            (
                InteractionState::Press,
                StateStyleOverride {
                    scale: Some(0.97),
                    translate_y: Some(1.0),
                    ..Default::default()
                },
            ),
        ]),
        on_click: None,
        transition: TransitionSpec {
            duration_token: "$duration.fast".into(),
            easing_token: "$easing.spring.snappy".into(),
        },
    }
}

fn card_interaction() -> NodeInteraction {
    NodeInteraction {
        states: BTreeMap::from([(
            InteractionState::Hover,
            StateStyleOverride {
                translate_y: Some(-2.0),
                shadow_token: Some("$shadow.md".into()),
                ..Default::default()
            },
        )]),
        on_click: None,
        transition: TransitionSpec {
            duration_token: "$duration.fast".into(),
            easing_token: "$easing.standard".into(),
        },
    }
}

/// Builds a rich, lint-clean multi-screen starter document (`screen_desktop` 1440px + `screen_mobile` 390px)
/// showcasing all 15 UI components, BooleanGroup mark, Vector Rigs, Choreography, and `lockedByHuman` protection.
pub fn build_starter_document() -> DesignDocument {
    let mut doc = DesignDocument::new("codesign_studio_v1", "Codesign AI Analytics Suite");
    doc.root_screen_ids = vec!["screen_desktop".into(), "screen_mobile".into()];

    let mut insert = |n: DesignNode| {
        doc.nodes.insert(n.id.clone(), n);
    };

    // --- DESKTOP SCREEN (1440px) ---
    insert(node(
        "nav_badge",
        "Protocol Badge",
        SemanticRole::Badge,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "Badge".into(),
            variant: "info".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("IR v1.0")),
                ("dot".into(), serde_json::json!(true)),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "nav_docs_btn",
        "Docs Nav Button",
        SemanticRole::Generic,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "Button".into(),
            variant: "ghost".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Schema Spec")),
                ("size".into(), serde_json::json!("sm")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "nav_bell_rig",
        "Alert Bell Rig",
        SemanticRole::Generic,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle::default(),
        None,
        NodeKind::Vector {
            asset_key: "$vector.bell".into(),
            size: 24.0,
            color_token: Some("$color.text.primary".into()),
        },
    ));
    insert(node(
        "nav_export_btn",
        "Export CTA",
        SemanticRole::Generic,
        false,
        Some("shared_cta_export"),
        LayoutStyle::default(),
        SurfaceStyle::default(),
        Some(button_interaction()),
        NodeKind::ComponentInstance {
            component: "Button".into(),
            variant: "primary".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Compile React")),
                ("size".into(), serde_json::json!("md")),
                ("icon".into(), serde_json::json!("$icon.download")),
            ]),
            slots: BTreeMap::new(),
        },
    ));

    // Locked Navbar so designers can test lockedByHuman protection immediately!
    insert(node(
        "desktop_navbar",
        "Primary Navbar (Locked)",
        SemanticRole::Header,
        true,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "Navbar".into(),
            variant: "solid".into(),
            props: BTreeMap::from([
                ("brandTitle".into(), serde_json::json!("Codesign Studio")),
                ("sticky".into(), serde_json::json!(true)),
            ]),
            slots: BTreeMap::from([
                ("navItems".into(), vec!["nav_badge".into(), "nav_docs_btn".into()]),
                ("actions".into(), vec!["nav_bell_rig".into(), "nav_export_btn".into()]),
            ]),
        },
    ));

    // Sidebar items
    insert(node(
        "sb_item_1",
        "Sidebar Overview",
        SemanticRole::Nav,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle {
            background_token: Some("$color.brand.soft".into()),
            radius_token: Some("$radius.md".into()),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "ListItem".into(),
            variant: "interactive".into(),
            props: BTreeMap::from([
                ("title".into(), serde_json::json!("Pipeline Gate")),
                ("subtitle".into(), serde_json::json!("IR + Taffy + Linter")),
                ("icon".into(), serde_json::json!("$icon.dashboard")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "sb_item_2",
        "Sidebar Tokens",
        SemanticRole::Nav,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "ListItem".into(),
            variant: "interactive".into(),
            props: BTreeMap::from([
                ("title".into(), serde_json::json!("Semantic Tokens")),
                ("subtitle".into(), serde_json::json!("Light & Dark WCAG AA")),
                ("icon".into(), serde_json::json!("$icon.sparkle")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "sb_footer_badge",
        "WCAG Badge",
        SemanticRole::Badge,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "Badge".into(),
            variant: "success".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("WCAG AA Verified")),
                ("dot".into(), serde_json::json!(true)),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "desktop_sidebar",
        "Navigation Sidebar",
        SemanticRole::Aside,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fixed(260.0),
            height: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "Sidebar".into(),
            variant: "default".into(),
            props: BTreeMap::from([
                ("brandTitle".into(), serde_json::json!("Workspace")),
                ("activeItemId".into(), serde_json::json!("sb_item_1")),
            ]),
            slots: BTreeMap::from([
                ("groups".into(), vec!["sb_item_1".into(), "sb_item_2".into()]),
                ("footer".into(), vec!["sb_footer_badge".into()]),
            ]),
        },
    ));

    // AlertBanner
    insert(node(
        "alert_action_btn",
        "Inspect Gate Action",
        SemanticRole::Generic,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "Button".into(),
            variant: "secondary".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Validate Tree")),
                ("size".into(), serde_json::json!("sm")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "hero_alert",
        "Quality Gate Banner",
        SemanticRole::Section,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle {
            radius_token: Some("$radius.md".into()),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "AlertBanner".into(),
            variant: "info".into(),
            props: BTreeMap::from([
                ("title".into(), serde_json::json!("Deterministic Pipeline Active")),
                ("description".into(), serde_json::json!("All layouts solved by Taffy + fontdue with zero magic coordinates.")),
            ]),
            slots: BTreeMap::from([("action".into(), vec!["alert_action_btn".into()])]),
        },
    ));

    // Hero Header with H1, subtitle, BooleanGroup mark, and Vector check-circle rig
    insert(node(
        "hero_title",
        "Hero Heading",
        SemanticRole::H1,
        false,
        Some("shared_hero_title"),
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Text {
            content: "Deterministic AI-Native Design Engine".into(),
            typography_token: "$type.heading.lg".into(),
            color_token: "$color.text.primary".into(),
            max_lines: None,
            align: None,
        },
    ));
    insert(node(
        "hero_sub",
        "Hero Subtitle",
        SemanticRole::Paragraph,
        false,
        Some("shared_hero_sub"),
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Text {
            content: "Constrained Semantic Design IR, transactional MCP patches, and dual-loop geometry verification.".into(),
            typography_token: "$type.body.md".into(),
            color_token: "$color.text.secondary".into(),
            max_lines: None,
            align: None,
        },
    ));
    insert(node(
        "hero_text_col",
        "Hero Copy",
        SemanticRole::Section,
        false,
        None,
        LayoutStyle {
            direction: FlexDirection::Column,
            gap_token: "$space.1".to_string(),
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Container {
            children: vec!["hero_title".into(), "hero_sub".into()],
        },
    ));
    insert(node(
        "hero_bool_mark",
        "Boolean Emblem",
        SemanticRole::Generic,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle::default(),
        None,
        NodeKind::BooleanGroup {
            op: BooleanOp::Union,
            shapes: vec![
                PrimitiveShape::Circle { cx: 20.0, cy: 24.0, r: 14.0 },
                PrimitiveShape::Rect { x: 20.0, y: 10.0, width: 22.0, height: 28.0, rx: 6.0 },
            ],
            fill_token: "$color.brand.primary".into(),
            stroke_token: None,
            width: 52.0,
            height: 48.0,
        },
    ));
    insert(node(
        "hero_check_rig",
        "Status Check Rig",
        SemanticRole::Generic,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle::default(),
        None,
        NodeKind::Vector {
            asset_key: "$vector.check-circle".into(),
            size: 32.0,
            color_token: Some("$color.status.success".into()),
        },
    ));
    insert(node(
        "hero_row",
        "Hero Header Row",
        SemanticRole::Section,
        false,
        None,
        LayoutStyle {
            direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            gap_token: "$space.4".into(),
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Container {
            children: vec!["hero_bool_mark".into(), "hero_text_col".into(), "hero_check_rig".into()],
        },
    ));

    // Tabs
    insert(node(
        "main_tabs",
        "Workspace Tabs",
        SemanticRole::Nav,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "Tabs".into(),
            variant: "underline".into(),
            props: BTreeMap::from([
                ("items".into(), serde_json::json!(["Overview", "Benchmark Pass^3", "Motion Specs", "Export AST"])),
                ("activeKey".into(), serde_json::json!("Overview")),
                ("size".into(), serde_json::json!("md")),
            ]),
            slots: BTreeMap::new(),
        },
    ));

    // 4 StatCards inside Grid
    insert(node(
        "kpi_1",
        "Schema Pass Rate",
        SemanticRole::Card,
        false,
        Some("shared_kpi_1"),
        LayoutStyle::default(),
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            radius_token: Some("$radius.lg".into()),
            shadow_token: Some("$shadow.sm".into()),
            ..Default::default()
        },
        Some(card_interaction()),
        NodeKind::ComponentInstance {
            component: "StatCard".into(),
            variant: "highlighted".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Schema Valid Rate")),
                ("value".into(), serde_json::json!("100.0%")),
                ("delta".into(), serde_json::json!("+12.4%")),
                ("deltaTrend".into(), serde_json::json!("up")),
                ("icon".into(), serde_json::json!("$icon.check")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "kpi_2",
        "Pass3 Gate",
        SemanticRole::Card,
        false,
        Some("shared_kpi_2"),
        LayoutStyle::default(),
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            radius_token: Some("$radius.lg".into()),
            shadow_token: Some("$shadow.sm".into()),
            ..Default::default()
        },
        Some(card_interaction()),
        NodeKind::ComponentInstance {
            component: "StatCard".into(),
            variant: "default".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("20-Page Pass^3")),
                ("value".into(), serde_json::json!("95.0%")),
                ("delta".into(), serde_json::json!("+9.2%")),
                ("deltaTrend".into(), serde_json::json!("up")),
                ("icon".into(), serde_json::json!("$icon.star")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "kpi_3",
        "Linter Errors",
        SemanticRole::Card,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            radius_token: Some("$radius.lg".into()),
            shadow_token: Some("$shadow.sm".into()),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "StatCard".into(),
            variant: "default".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Active Lint Errors")),
                ("value".into(), serde_json::json!("0")),
                ("delta".into(), serde_json::json!("0% violations")),
                ("deltaTrend".into(), serde_json::json!("flat")),
                ("icon".into(), serde_json::json!("$icon.filter")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "kpi_4",
        "VLM Mean Score",
        SemanticRole::Card,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            radius_token: Some("$radius.lg".into()),
            shadow_token: Some("$shadow.sm".into()),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "StatCard".into(),
            variant: "default".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Visual 5-Dim Mean")),
                ("value".into(), serde_json::json!("4.64 / 5")),
                ("delta".into(), serde_json::json!("PASS >= 4.2")),
                ("deltaTrend".into(), serde_json::json!("up")),
                ("icon".into(), serde_json::json!("$icon.sparkle")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "kpi_grid",
        "KPI Metrics Grid",
        SemanticRole::Section,
        false,
        Some("shared_kpi_grid"),
        LayoutStyle {
            mode: LayoutMode::Grid,
            grid_columns: Some(4),
            gap_token: "$space.4".into(),
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Container {
            children: vec!["kpi_1".into(), "kpi_2".into(), "kpi_3".into(), "kpi_4".into()],
        },
    ));

    // DataTable inside Card
    insert(node(
        "table_live_badge",
        "Live Badge",
        SemanticRole::Badge,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "Badge".into(),
            variant: "success".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("60 Runs")),
                ("dot".into(), serde_json::json!(true)),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "benchmark_table",
        "Gate Results Table",
        SemanticRole::List,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            radius_token: Some("$radius.lg".into()),
            shadow_token: Some("$shadow.sm".into()),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "DataTable".into(),
            variant: "default".into(),
            props: BTreeMap::from([
                ("columns".into(), serde_json::json!(["Suite Category", "Schema", "Linter", "Pass^3"])),
                (
                    "rows".into(),
                    serde_json::json!([
                        ["Marketing Landing (4)", "100%", "0 err", "PASS"],
                        ["SaaS Dashboards (5)", "100%", "0 err", "PASS"],
                        ["Forms & Modals (4)", "100%", "0 err", "PASS"],
                        ["Locked Subtree Edits (4)", "100%", "0% viol", "PASS"]
                    ]),
                ),
                ("striped".into(), serde_json::json!(true)),
            ]),
            slots: BTreeMap::from([("toolbar".into(), vec!["table_live_badge".into()])]),
        },
    ));

    // Config Form Card
    insert(node(
        "cfg_input",
        "Workspace Title Input",
        SemanticRole::Form,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "InputField".into(),
            variant: "default".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Design System Namespace")),
                ("value".into(), serde_json::json!("codesign-semantic-v1")),
                ("helperText".into(), serde_json::json!("Strict token validation enforced at MCP layer")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "cfg_select",
        "Export Target Select",
        SemanticRole::Form,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "SelectField".into(),
            variant: "default".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Deterministic Target")),
                ("value".into(), serde_json::json!("React + Tailwind v4")),
                ("options".into(), serde_json::json!(["React + Tailwind v4", "motion/react", "Lottie JSON 5.7+"])),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "cfg_toggle",
        "Auto Relock Toggle",
        SemanticRole::Form,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "ToggleControl".into(),
            variant: "switch".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Protect lockedByHuman Subtrees")),
                ("description".into(), serde_json::json!("Require explicit approval before AI patches locked components")),
                ("checked".into(), serde_json::json!(true)),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "cfg_save_btn",
        "Save Config Button",
        SemanticRole::Generic,
        false,
        Some("shared_save_btn"),
        LayoutStyle::default(),
        SurfaceStyle::default(),
        Some(button_interaction()),
        NodeKind::ComponentInstance {
            component: "Button".into(),
            variant: "primary".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Apply Policy")),
                ("size".into(), serde_json::json!("md")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "cfg_reset_btn",
        "Reset Config Button",
        SemanticRole::Generic,
        false,
        None,
        LayoutStyle::default(),
        SurfaceStyle::default(),
        None,
        NodeKind::ComponentInstance {
            component: "Button".into(),
            variant: "ghost".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Reset")),
                ("size".into(), serde_json::json!("md")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "cfg_card",
        "Engine Guardrails Card",
        SemanticRole::Card,
        false,
        None,
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            radius_token: Some("$radius.lg".into()),
            shadow_token: Some("$shadow.md".into()),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "Card".into(),
            variant: "elevated".into(),
            props: BTreeMap::from([
                ("title".into(), serde_json::json!("Guardrail Configuration")),
                ("subtitle".into(), serde_json::json!("Headless transaction & export settings")),
                ("padding".into(), serde_json::json!("md")),
            ]),
            slots: BTreeMap::from([
                ("body".into(), vec!["cfg_input".into(), "cfg_select".into(), "cfg_toggle".into()]),
                ("footer".into(), vec!["cfg_reset_btn".into(), "cfg_save_btn".into()]),
            ]),
        },
    ));

    insert(node(
        "content_grid",
        "Main Content Split",
        SemanticRole::Section,
        false,
        Some("shared_content_grid"),
        LayoutStyle {
            mode: LayoutMode::Grid,
            grid_columns: Some(2),
            gap_token: "$space.6".into(),
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Container {
            children: vec!["benchmark_table".into(), "cfg_card".into()],
        },
    ));

    insert(node(
        "main_col",
        "Main Content Area",
        SemanticRole::Main,
        false,
        None,
        LayoutStyle {
            direction: FlexDirection::Column,
            gap_token: "$space.6".into(),
            padding: PaddingTokens::uniform("$space.6"),
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Container {
            children: vec![
                "hero_alert".into(),
                "hero_row".into(),
                "main_tabs".into(),
                "kpi_grid".into(),
                "content_grid".into(),
            ],
        },
    ));

    insert(node(
        "body_row",
        "Workspace Body",
        SemanticRole::Section,
        false,
        None,
        LayoutStyle {
            direction: FlexDirection::Row,
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Container {
            children: vec!["desktop_sidebar".into(), "main_col".into()],
        },
    ));

    insert(node(
        "screen_desktop",
        "Desktop Analytics (1440px)",
        SemanticRole::Screen,
        false,
        None,
        LayoutStyle {
            direction: FlexDirection::Column,
            ..Default::default()
        },
        SurfaceStyle {
            background_token: Some("$color.bg.canvas".into()),
            ..Default::default()
        },
        None,
        NodeKind::Screen {
            viewport: ViewportPreset::Desktop,
            width: 1440.0,
            min_height: 900.0,
            responsive_group: Some("analytics_home".into()),
            children: vec!["desktop_navbar".into(), "body_row".into()],
        },
    ));

    // --- MOBILE SCREEN (390px) sharing responsive group & shared_id nodes ---
    insert(node(
        "mob_title",
        "Mobile Heading",
        SemanticRole::H1,
        false,
        Some("shared_hero_title"),
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Text {
            content: "Deterministic AI-Native Design Engine".into(),
            typography_token: "$type.heading.md".into(),
            color_token: "$color.text.primary".into(),
            max_lines: None,
            align: None,
        },
    ));
    insert(node(
        "mob_sub",
        "Mobile Subtitle",
        SemanticRole::Paragraph,
        false,
        Some("shared_hero_sub"),
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        None,
        NodeKind::Text {
            content: "Semantic Design IR + Taffy + WCAG AA verification.".into(),
            typography_token: "$type.body.md".into(),
            color_token: "$color.text.secondary".into(),
            max_lines: None,
            align: None,
        },
    ));
    insert(node(
        "mob_kpi_1",
        "Mobile KPI 1",
        SemanticRole::Card,
        false,
        Some("shared_kpi_1"),
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            radius_token: Some("$radius.lg".into()),
            shadow_token: Some("$shadow.sm".into()),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "StatCard".into(),
            variant: "highlighted".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Schema Valid Rate")),
                ("value".into(), serde_json::json!("100.0%")),
                ("delta".into(), serde_json::json!("+12.4%")),
                ("deltaTrend".into(), serde_json::json!("up")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "mob_kpi_2",
        "Mobile KPI 2",
        SemanticRole::Card,
        false,
        Some("shared_kpi_2"),
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle {
            background_token: Some("$color.surface.card".into()),
            border_token: Some("$color.border.default".into()),
            border_width: Some(1.0),
            radius_token: Some("$radius.lg".into()),
            shadow_token: Some("$shadow.sm".into()),
            ..Default::default()
        },
        None,
        NodeKind::ComponentInstance {
            component: "StatCard".into(),
            variant: "default".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("20-Page Pass^3")),
                ("value".into(), serde_json::json!("95.0%")),
                ("delta".into(), serde_json::json!("+9.2%")),
                ("deltaTrend".into(), serde_json::json!("up")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "mob_cta",
        "Mobile Primary CTA",
        SemanticRole::Generic,
        false,
        Some("shared_save_btn"),
        LayoutStyle {
            width: SizingConstraint::Fill,
            ..Default::default()
        },
        SurfaceStyle::default(),
        Some(button_interaction()),
        NodeKind::ComponentInstance {
            component: "Button".into(),
            variant: "primary".into(),
            props: BTreeMap::from([
                ("label".into(), serde_json::json!("Compile React")),
                ("size".into(), serde_json::json!("lg")),
            ]),
            slots: BTreeMap::new(),
        },
    ));
    insert(node(
        "screen_mobile",
        "Mobile Analytics (390px)",
        SemanticRole::Screen,
        false,
        None,
        LayoutStyle {
            direction: FlexDirection::Column,
            gap_token: "$space.4".into(),
            padding: PaddingTokens::uniform("$space.4"),
            ..Default::default()
        },
        SurfaceStyle {
            background_token: Some("$color.bg.canvas".into()),
            ..Default::default()
        },
        None,
        NodeKind::Screen {
            viewport: ViewportPreset::Mobile,
            width: 390.0,
            min_height: 700.0,
            responsive_group: Some("analytics_home".into()),
            children: vec![
                "mob_title".into(),
                "mob_sub".into(),
                "mob_kpi_1".into(),
                "mob_kpi_2".into(),
                "mob_cta".into(),
            ],
        },
    ));

    // Motion Choreography + Vector Rigs
    doc.motion.choreography_tracks.push(ChoreographyTrack {
        id: "track_kpi_entrance".into(),
        screen_id: "screen_desktop".into(),
        name: "KPI Stagger Entrance".into(),
        mode: ChoreographyMode::Stagger,
        stagger_token: Some("$stagger.tight".into()),
        items: vec![
            ChoreographyItem {
                node_id: "kpi_1".into(),
                preset: ChoreographyPreset::FadeUp,
                duration_token: "$duration.normal".into(),
                easing_token: "$easing.enter".into(),
                delay_ms: 0,
                loop_infinite: false,
                extra_properties: vec![],
            },
            ChoreographyItem {
                node_id: "kpi_2".into(),
                preset: ChoreographyPreset::FadeUp,
                duration_token: "$duration.normal".into(),
                easing_token: "$easing.enter".into(),
                delay_ms: 0,
                loop_infinite: false,
                extra_properties: vec![],
            },
            ChoreographyItem {
                node_id: "kpi_3".into(),
                preset: ChoreographyPreset::FadeUp,
                duration_token: "$duration.normal".into(),
                easing_token: "$easing.enter".into(),
                delay_ms: 0,
                loop_infinite: false,
                extra_properties: vec![],
            },
            ChoreographyItem {
                node_id: "kpi_4".into(),
                preset: ChoreographyPreset::FadeUp,
                duration_token: "$duration.normal".into(),
                easing_token: "$easing.enter".into(),
                delay_ms: 0,
                loop_infinite: false,
                extra_properties: vec![],
            },
        ],
    });

    doc.motion.vector_animations.push(VectorRigAnimation {
        node_id: "hero_check_rig".into(),
        tracks: vec![
            VectorPartTrack {
                part_id: "circle_ring".into(),
                keyframes: vec![
                    VectorPartKeyframe {
                        at: 0.0,
                        rotate_deg: None,
                        scale: None,
                        translate_x: None,
                        translate_y: None,
                        opacity: Some(0.2),
                        trim_start: Some(0.0),
                        trim_end: Some(0.0),
                        morph_to: None,
                    },
                    VectorPartKeyframe {
                        at: 0.65,
                        rotate_deg: None,
                        scale: None,
                        translate_x: None,
                        translate_y: None,
                        opacity: Some(1.0),
                        trim_start: Some(0.0),
                        trim_end: Some(1.0),
                        morph_to: None,
                    },
                ],
                duration_token: "$duration.normal".into(),
                easing_token: "$easing.enter".into(),
                loop_infinite: false,
            },
            VectorPartTrack {
                part_id: "check_stroke".into(),
                keyframes: vec![
                    VectorPartKeyframe {
                        at: 0.0,
                        rotate_deg: None,
                        scale: None,
                        translate_x: None,
                        translate_y: None,
                        opacity: Some(0.0),
                        trim_start: Some(0.0),
                        trim_end: Some(0.0),
                        morph_to: None,
                    },
                    VectorPartKeyframe {
                        at: 0.55,
                        rotate_deg: None,
                        scale: None,
                        translate_x: None,
                        translate_y: None,
                        opacity: Some(1.0),
                        trim_start: Some(0.0),
                        trim_end: Some(0.0),
                        morph_to: None,
                    },
                    VectorPartKeyframe {
                        at: 1.0,
                        rotate_deg: None,
                        scale: None,
                        translate_x: None,
                        translate_y: None,
                        opacity: Some(1.0),
                        trim_start: Some(0.0),
                        trim_end: Some(1.0),
                        morph_to: None,
                    },
                ],
                duration_token: "$duration.normal".into(),
                easing_token: "$easing.spring.snappy".into(),
                loop_infinite: false,
            },
        ],
    });

    doc.motion.vector_animations.push(VectorRigAnimation {
        node_id: "nav_bell_rig".into(),
        tracks: vec![
            VectorPartTrack {
                part_id: "bell_body".into(),
                keyframes: vec![
                    VectorPartKeyframe { at: 0.0, rotate_deg: Some(0.0), scale: None, translate_x: None, translate_y: None, opacity: None, trim_start: None, trim_end: None, morph_to: None },
                    VectorPartKeyframe { at: 0.25, rotate_deg: Some(14.0), scale: None, translate_x: None, translate_y: None, opacity: None, trim_start: None, trim_end: None, morph_to: None },
                    VectorPartKeyframe { at: 0.55, rotate_deg: Some(-10.0), scale: None, translate_x: None, translate_y: None, opacity: None, trim_start: None, trim_end: None, morph_to: None },
                    VectorPartKeyframe { at: 0.8, rotate_deg: Some(5.0), scale: None, translate_x: None, translate_y: None, opacity: None, trim_start: None, trim_end: None, morph_to: None },
                    VectorPartKeyframe { at: 1.0, rotate_deg: Some(0.0), scale: None, translate_x: None, translate_y: None, opacity: None, trim_start: None, trim_end: None, morph_to: None },
                ],
                duration_token: "$duration.normal".into(),
                easing_token: "$easing.spring.gentle".into(),
                loop_infinite: false,
            },
            VectorPartTrack {
                part_id: "badge_dot".into(),
                keyframes: vec![
                    VectorPartKeyframe { at: 0.0, rotate_deg: None, scale: Some(0.2), translate_x: None, translate_y: None, opacity: Some(0.0), trim_start: None, trim_end: None, morph_to: None },
                    VectorPartKeyframe { at: 0.5, rotate_deg: None, scale: Some(1.2), translate_x: None, translate_y: None, opacity: Some(1.0), trim_start: None, trim_end: None, morph_to: None },
                    VectorPartKeyframe { at: 1.0, rotate_deg: None, scale: Some(1.0), translate_x: None, translate_y: None, opacity: Some(1.0), trim_start: None, trim_end: None, morph_to: None },
                ],
                duration_token: "$duration.fast".into(),
                easing_token: "$easing.spring.snappy".into(),
                loop_infinite: false,
            },
        ],
    });

    doc
}
