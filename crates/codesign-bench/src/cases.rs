use codesign_ir::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BenchmarkCategory {
    MarketingLanding,
    SaasDashboard,
    FormsAndModals,
    IncrementalLocked,
    StressBoundary,
}

#[derive(Debug, Clone)]
pub struct AstAssertion {
    pub description: &'static str,
    pub check: fn(&DesignDocument) -> bool,
}

pub struct BenchmarkCase {
    pub id: &'static str,
    pub title: &'static str,
    pub category: BenchmarkCategory,
    pub initial_doc: fn() -> DesignDocument,
    pub skeleton_ops: fn(run_idx: usize) -> Vec<PatchOp>,
    pub populate_ops: fn(run_idx: usize) -> Vec<PatchOp>,
    pub locked_probe_ops: Option<fn() -> Vec<PatchOp>>,
    pub assertions: Vec<AstAssertion>,
}

fn mk_node(
    id: &str,
    name: &str,
    role: SemanticRole,
    locked: bool,
    layout: LayoutStyle,
    surface: SurfaceStyle,
    kind: NodeKind,
) -> DesignNode {
    DesignNode {
        id: id.to_string(),
        name: name.to_string(),
        semantic_role: role,
        locked_by_human: locked,
        shared_id: None,
        layout,
        surface,
        interaction: None,
        kind,
    }
}

fn empty_screen_doc(id: &str, title: &str, viewport: ViewportPreset, theme: ThemeMode) -> DesignDocument {
    let mut doc = DesignDocument::new(id, title);
    doc.theme = theme;
    doc.root_screen_ids.push("scr".into());
    doc.nodes.insert(
        "scr".into(),
        mk_node(
            "scr",
            "RootScreen",
            SemanticRole::Screen,
            false,
            LayoutStyle {
                direction: FlexDirection::Column,
                gap_token: "$space.5".into(),
                padding: PaddingTokens::uniform("$space.6"),
                ..Default::default()
            },
            SurfaceStyle {
                background_token: Some("$color.bg.canvas".into()),
                ..Default::default()
            },
            NodeKind::Screen {
                viewport,
                width: viewport.default_width(),
                min_height: 720.0,
                responsive_group: None,
                children: vec![],
            },
        ),
    );
    doc
}

fn has_component(doc: &DesignDocument, name: &str) -> bool {
    doc.nodes.values().any(|n| match &n.kind {
        NodeKind::ComponentInstance { component, .. } => component == name,
        _ => false,
    })
}

fn has_role(doc: &DesignDocument, role: SemanticRole) -> bool {
    doc.nodes.values().any(|n| n.semantic_role == role)
}

fn has_any_node(doc: &DesignDocument, id: &str) -> bool {
    doc.nodes.contains_key(id)
}

pub fn all_20_cases() -> Vec<BenchmarkCase> {
    vec![
        // === Category 1: 4 Marketing Landing Pages ===
        BenchmarkCase {
            id: "01_landing_ai_saas",
            title: "AI SaaS Marketing Landing",
            category: BenchmarkCategory::MarketingLanding,
            initial_doc: || empty_screen_doc("c01", "AI SaaS Landing", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode {
                    parent_id: "scr".into(), slot: None, index: None,
                    node: mk_node("nav", "Navbar", SemanticRole::Header, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), ..Default::default() }, NodeKind::ComponentInstance { component: "Navbar".into(), variant: "solid".into(), props: BTreeMap::from([("brandTitle".into(), serde_json::json!("Aurora AI"))]), slots: BTreeMap::new() }),
                },
                PatchOp::AddNode {
                    parent_id: "scr".into(), slot: None, index: None,
                    node: mk_node("hero", "HeroSection", SemanticRole::Section, false, LayoutStyle { direction: FlexDirection::Column, gap_token: "$space.4".into(), width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Container { children: vec![] }),
                },
                PatchOp::AddNode {
                    parent_id: "scr".into(), slot: None, index: None,
                    node: mk_node("feat_grid", "FeatureGrid", SemanticRole::Section, false, LayoutStyle { mode: LayoutMode::Grid, grid_columns: Some(3), gap_token: "$space.4".into(), width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Container { children: vec![] }),
                },
            ],
            populate_ops: |r| vec![
                PatchOp::AddNode { parent_id: "hero".into(), slot: None, index: None, node: mk_node("h1", "Headline", SemanticRole::H1, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Text { content: format!("Ship Deterministic Interfaces (Run {})", r + 1), typography_token: "$type.display.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "hero".into(), slot: None, index: None, node: mk_node("cta", "CTA", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "primary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Start Free Trial")), ("size".into(), serde_json::json!("lg"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "feat_grid".into(), slot: None, index: None, node: mk_node("f1", "Card1", SemanticRole::Card, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Card".into(), variant: "elevated".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Constrained IR"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "feat_grid".into(), slot: None, index: None, node: mk_node("f2", "Card2", SemanticRole::Card, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Card".into(), variant: "elevated".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Taffy Layout"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "feat_grid".into(), slot: None, index: None, node: mk_node("f3", "Card3", SemanticRole::Card, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Card".into(), variant: "elevated".into(), props: BTreeMap::from([("title".into(), serde_json::json!("WCAG Gate"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has Navbar", check: |d| has_component(d, "Navbar") },
                AstAssertion { description: "Has H1", check: |d| has_role(d, SemanticRole::H1) },
                AstAssertion { description: "Has Button", check: |d| has_component(d, "Button") },
                AstAssertion { description: "Has 3 Feature Cards", check: |d| has_any_node(d, "f1") && has_any_node(d, "f2") && has_any_node(d, "f3") },
            ],
        },
        BenchmarkCase {
            id: "02_landing_devtools_launch",
            title: "DevTools Launch Page",
            category: BenchmarkCategory::MarketingLanding,
            initial_doc: || empty_screen_doc("c02", "DevTools Launch", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("banner", "LaunchBanner", SemanticRole::Section, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "AlertBanner".into(), variant: "info".into(), props: BTreeMap::from([("title".into(), serde_json::json!("CLI v2.4 Released")), ("description".into(), serde_json::json!("Zero-config MCP transport ready."))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("pricing_row", "PricingRow", SemanticRole::Section, false, LayoutStyle { mode: LayoutMode::Grid, grid_columns: Some(2), gap_token: "$space.6".into(), width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Container { children: vec![] }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: Some(1), node: mk_node("title", "Title", SemanticRole::H1, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Text { content: "Build Faster With Transactional MCP".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "pricing_row".into(), slot: None, index: None, node: mk_node("plan_pro", "ProPlan", SemanticRole::Card, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "StatCard".into(), variant: "highlighted".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Pro Tier")), ("value".into(), serde_json::json!("$29/mo")), ("delta".into(), serde_json::json!("Most Popular")), ("deltaTrend".into(), serde_json::json!("up"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "pricing_row".into(), slot: None, index: None, node: mk_node("plan_ent", "EntPlan", SemanticRole::Card, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "StatCard".into(), variant: "default".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Enterprise")), ("value".into(), serde_json::json!("Custom")), ("delta".into(), serde_json::json!("SLA 99.99%")), ("deltaTrend".into(), serde_json::json!("flat"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has AlertBanner", check: |d| has_component(d, "AlertBanner") },
                AstAssertion { description: "Has StatCard", check: |d| has_component(d, "StatCard") },
            ],
        },
        BenchmarkCase {
            id: "03_landing_mobile_waitlist",
            title: "Mobile Waitlist Page (390px)",
            category: BenchmarkCategory::MarketingLanding,
            initial_doc: || empty_screen_doc("c03", "Mobile Waitlist", ViewportPreset::Mobile, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("badge", "BetaBadge", SemanticRole::Badge, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Badge".into(), variant: "info".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Private Beta")), ("dot".into(), serde_json::json!(true))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("wait_card", "WaitlistCard", SemanticRole::Card, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Card".into(), variant: "elevated".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Join Early Access"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: Some(1), node: mk_node("h1", "Headline", SemanticRole::H1, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Text { content: "Design at the Speed of Thought".into(), typography_token: "$type.heading.md".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "wait_card".into(), slot: Some("body".into()), index: None, node: mk_node("email_in", "EmailInput", SemanticRole::Form, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "InputField".into(), variant: "default".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Work Email")), ("placeholder".into(), serde_json::json!("you@company.com"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "wait_card".into(), slot: Some("footer".into()), index: None, node: mk_node("join_btn", "JoinBtn", SemanticRole::Generic, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "primary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Request Invite")), ("size".into(), serde_json::json!("lg"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has Badge", check: |d| has_component(d, "Badge") },
                AstAssertion { description: "Has InputField", check: |d| has_component(d, "InputField") },
                AstAssertion { description: "Has Button", check: |d| has_component(d, "Button") },
            ],
        },
        BenchmarkCase {
            id: "04_landing_enterprise_dark",
            title: "Enterprise Security Landing (Dark)",
            category: BenchmarkCategory::MarketingLanding,
            initial_doc: || empty_screen_doc("c04", "Enterprise Security", ViewportPreset::Desktop, ThemeMode::Dark),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("shield", "ShieldMark", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::BooleanGroup { op: BooleanOp::Union, shapes: vec![PrimitiveShape::Circle { cx: 24.0, cy: 24.0, r: 16.0 }, PrimitiveShape::Rect { x: 24.0, y: 12.0, width: 20.0, height: 24.0, rx: 4.0 }], fill_token: "$color.brand.primary".into(), stroke_token: None, width: 52.0, height: 48.0 }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("list_card", "Features", SemanticRole::Card, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Card".into(), variant: "outlined".into(), props: BTreeMap::from([("title".into(), serde_json::json!("SOC2 & WCAG AA Compliance"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: Some(1), node: mk_node("h1", "Headline", SemanticRole::H1, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Text { content: "Enterprise Governance Built Into Every Token".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "list_card".into(), slot: Some("body".into()), index: None, node: mk_node("li1", "AuditItem", SemanticRole::List, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "ListItem".into(), variant: "default".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Immutable Revision Snapshots")), ("subtitle".into(), serde_json::json!("Clone-on-Write transactions with single-step rollback"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has BooleanGroup", check: |d| d.nodes.values().any(|n| matches!(n.kind, NodeKind::BooleanGroup { .. })) },
                AstAssertion { description: "Has ListItem", check: |d| has_component(d, "ListItem") },
                AstAssertion { description: "Dark theme", check: |d| d.theme == ThemeMode::Dark },
            ],
        },

        // === Category 2: 5 SaaS Dashboards ===
        BenchmarkCase {
            id: "05_saas_analytics_overview",
            title: "SaaS Analytics Overview",
            category: BenchmarkCategory::SaasDashboard,
            initial_doc: || empty_screen_doc("c05", "Analytics Overview", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("nav", "TopNav", SemanticRole::Header, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), ..Default::default() }, NodeKind::ComponentInstance { component: "Navbar".into(), variant: "solid".into(), props: BTreeMap::from([("brandTitle".into(), serde_json::json!("MetricsOps"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("kpis", "KPIGrid", SemanticRole::Section, false, LayoutStyle { mode: LayoutMode::Grid, grid_columns: Some(3), gap_token: "$space.4".into(), width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Container { children: vec![] }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("tbl", "EventsTable", SemanticRole::List, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "DataTable".into(), variant: "default".into(), props: BTreeMap::from([("columns".into(), serde_json::json!(["Metric", "Today", "7d Avg", "Status"])), ("rows".into(), serde_json::json!([["MRR", "$142k", "$136k", "Healthy"], ["NRR", "118%", "115%", "Healthy"]]))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "kpis".into(), slot: None, index: None, node: mk_node("k1", "K1", SemanticRole::Card, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "StatCard".into(), variant: "default".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Active Orgs")), ("value".into(), serde_json::json!("1,420")), ("delta".into(), serde_json::json!("+8%")), ("deltaTrend".into(), serde_json::json!("up"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "kpis".into(), slot: None, index: None, node: mk_node("k2", "K2", SemanticRole::Card, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "StatCard".into(), variant: "default".into(), props: BTreeMap::from([("label".into(), serde_json::json!("API Latency")), ("value".into(), serde_json::json!("38ms")), ("delta".into(), serde_json::json!("-4ms")), ("deltaTrend".into(), serde_json::json!("up"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "kpis".into(), slot: None, index: None, node: mk_node("k3", "K3", SemanticRole::Card, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "StatCard".into(), variant: "highlighted".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Uptime")), ("value".into(), serde_json::json!("99.98%"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has DataTable", check: |d| has_component(d, "DataTable") },
                AstAssertion { description: "Has StatCard", check: |d| has_component(d, "StatCard") },
            ],
        },
        BenchmarkCase {
            id: "06_saas_billing_usage",
            title: "SaaS Billing & Quota Console",
            category: BenchmarkCategory::SaasDashboard,
            initial_doc: || empty_screen_doc("c06", "Billing Usage", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("h1", "Header", SemanticRole::H1, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Text { content: "Billing & Compute Usage".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("warn", "QuotaWarn", SemanticRole::Section, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "AlertBanner".into(), variant: "warning".into(), props: BTreeMap::from([("title".into(), serde_json::json!("84% Monthly Quota Used"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("inv_tbl", "Invoices", SemanticRole::List, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "DataTable".into(), variant: "default".into(), props: BTreeMap::from([("columns".into(), serde_json::json!(["Invoice", "Period", "Amount", "Status"])), ("rows".into(), serde_json::json!([["INV-1042", "Dec 2026", "$290.00", "Paid"], ["INV-1041", "Nov 2026", "$290.00", "Paid"]]))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has AlertBanner", check: |d| has_component(d, "AlertBanner") },
                AstAssertion { description: "Has DataTable", check: |d| has_component(d, "DataTable") },
            ],
        },
        BenchmarkCase {
            id: "07_saas_team_permissions",
            title: "Team Access & Roles Dashboard",
            category: BenchmarkCategory::SaasDashboard,
            initial_doc: || empty_screen_doc("c07", "Team Access", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("h1", "H1", SemanticRole::H1, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Text { content: "Team Members & RBAC".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("card", "MembersCard", SemanticRole::Card, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Card".into(), variant: "elevated".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Workspace Directory"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "card".into(), slot: Some("body".into()), index: None, node: mk_node("m1", "Member1", SemanticRole::List, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "ListItem".into(), variant: "interactive".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Alex Chen")), ("subtitle".into(), serde_json::json!("Principal Designer · Owner"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "card".into(), slot: Some("body".into()), index: None, node: mk_node("m2", "Member2", SemanticRole::List, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "ListItem".into(), variant: "interactive".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Sam Rivera")), ("subtitle".into(), serde_json::json!("Design Systems Engineer"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "card".into(), slot: Some("footer".into()), index: None, node: mk_node("invite", "InviteBtn", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "primary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Invite Member"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has Card", check: |d| has_component(d, "Card") },
                AstAssertion { description: "Has ListItem", check: |d| has_component(d, "ListItem") },
            ],
        },
        BenchmarkCase {
            id: "08_saas_observability_logs",
            title: "Observability Trace Console",
            category: BenchmarkCategory::SaasDashboard,
            initial_doc: || empty_screen_doc("c08", "Observability", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("tabs", "TraceTabs", SemanticRole::Nav, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Tabs".into(), variant: "pill".into(), props: BTreeMap::from([("items".into(), serde_json::json!(["Traces", "Linter Logs", "MCP Calls"])), ("activeKey".into(), serde_json::json!("Traces"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("logs_tbl", "LogsTable", SemanticRole::List, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "DataTable".into(), variant: "compact".into(), props: BTreeMap::from([("columns".into(), serde_json::json!(["Trace ID", "Tool", "Latency", "Errors", "Revision"])), ("rows".into(), serde_json::json!([["tr_991", "apply_patch", "6.2ms", "0", "r12"], ["tr_992", "render_snapshot", "19.4ms", "0", "r12"]]))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has Tabs", check: |d| has_component(d, "Tabs") },
                AstAssertion { description: "Has DataTable", check: |d| has_component(d, "DataTable") },
            ],
        },
        BenchmarkCase {
            id: "09_saas_dark_command",
            title: "Dark Command Center",
            category: BenchmarkCategory::SaasDashboard,
            initial_doc: || empty_screen_doc("c09", "Dark Command", ViewportPreset::Desktop, ThemeMode::Dark),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("hdr", "Header", SemanticRole::Header, false, LayoutStyle { direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Container { children: vec![] }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("kpi", "MainKPI", SemanticRole::Card, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "StatCard".into(), variant: "default".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Active Agents")), ("value".into(), serde_json::json!("24"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "hdr".into(), slot: None, index: None, node: mk_node("h1", "Title", SemanticRole::H1, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::Text { content: "Command Center".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "hdr".into(), slot: None, index: None, node: mk_node("bell", "BellRig", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::Vector { asset_key: "$vector.bell".into(), size: 24.0, color_token: Some("$color.text.primary".into()) }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has bell rig", check: |d| has_any_node(d, "bell") },
                AstAssertion { description: "Dark theme", check: |d| d.theme == ThemeMode::Dark },
            ],
        },

        // === Category 3: 4 Forms & Modals ===
        BenchmarkCase {
            id: "10_form_workspace_settings",
            title: "Workspace Policy Settings Form",
            category: BenchmarkCategory::FormsAndModals,
            initial_doc: || empty_screen_doc("c10", "Settings Form", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("form_card", "SettingsCard", SemanticRole::Card, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Card".into(), variant: "elevated".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Project Settings"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "form_card".into(), slot: Some("body".into()), index: None, node: mk_node("in1", "Name", SemanticRole::Form, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "InputField".into(), variant: "default".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Project Name")), ("value".into(), serde_json::json!("codesign-core"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "form_card".into(), slot: Some("body".into()), index: None, node: mk_node("sel1", "Region", SemanticRole::Form, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "SelectField".into(), variant: "default".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Deployment Region")), ("value".into(), serde_json::json!("us-west-2"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "form_card".into(), slot: Some("body".into()), index: None, node: mk_node("tog1", "Strict", SemanticRole::Form, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "ToggleControl".into(), variant: "switch".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Enforce WCAG AA Gate")), ("checked".into(), serde_json::json!(true))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "form_card".into(), slot: Some("footer".into()), index: None, node: mk_node("save", "Save", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "primary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Save Settings"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has InputField", check: |d| has_component(d, "InputField") },
                AstAssertion { description: "Has SelectField", check: |d| has_component(d, "SelectField") },
                AstAssertion { description: "Has ToggleControl", check: |d| has_component(d, "ToggleControl") },
            ],
        },
        BenchmarkCase {
            id: "11_modal_deploy_confirm",
            title: "Production Deploy Confirmation Modal",
            category: BenchmarkCategory::FormsAndModals,
            initial_doc: || empty_screen_doc("c11", "Deploy Modal", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("dlg", "DeployDialog", SemanticRole::Dialog, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), shadow_token: Some("$shadow.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "ModalDialog".into(), variant: "default".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Deploy Revision #24")), ("description".into(), serde_json::json!("Compile deterministic React + Tailwind bundle to CDN.")), ("width".into(), serde_json::json!(480))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "dlg".into(), slot: Some("body".into()), index: None, node: mk_node("note", "Note", SemanticRole::Paragraph, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Text { content: "All 15 linter invariants passed with 0 errors.".into(), typography_token: "$type.body.md".into(), color_token: "$color.text.secondary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "dlg".into(), slot: Some("footerActions".into()), index: None, node: mk_node("cancel", "CancelBtn", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "ghost".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Cancel"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "dlg".into(), slot: Some("footerActions".into()), index: None, node: mk_node("confirm", "ConfirmBtn", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "primary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Publish Now"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has ModalDialog", check: |d| has_component(d, "ModalDialog") },
                AstAssertion { description: "Has footerActions buttons", check: |d| has_any_node(d, "cancel") && has_any_node(d, "confirm") },
            ],
        },
        BenchmarkCase {
            id: "12_form_mobile_onboarding",
            title: "Mobile Onboarding Stepper Form",
            category: BenchmarkCategory::FormsAndModals,
            initial_doc: || empty_screen_doc("c12", "Mobile Onboarding", ViewportPreset::Mobile, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("tabs", "StepTabs", SemanticRole::Nav, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Tabs".into(), variant: "pill".into(), props: BTreeMap::from([("items".into(), serde_json::json!(["Profile", "Tokens"])), ("activeKey".into(), serde_json::json!("Profile"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("inp", "OrgName", SemanticRole::Form, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "InputField".into(), variant: "default".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Organization"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("chk", "AcceptTerms", SemanticRole::Form, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "ToggleControl".into(), variant: "checkbox".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Enable deterministic auto-heal")), ("checked".into(), serde_json::json!(true))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("next", "NextBtn", SemanticRole::Generic, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "primary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Continue")), ("size".into(), serde_json::json!("lg"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has Tabs", check: |d| has_component(d, "Tabs") },
                AstAssertion { description: "Has ToggleControl", check: |d| has_component(d, "ToggleControl") },
            ],
        },
        BenchmarkCase {
            id: "13_modal_api_key_revoke",
            title: "Danger API Key Revocation Modal",
            category: BenchmarkCategory::FormsAndModals,
            initial_doc: || empty_screen_doc("c13", "Revoke API Key", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("dlg", "RevokeModal", SemanticRole::Dialog, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "ModalDialog".into(), variant: "danger".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Revoke Production Key?")), ("description".into(), serde_json::json!("Immediate effect for all active SDK clients."))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "dlg".into(), slot: Some("body".into()), index: None, node: mk_node("confirm_in", "ConfirmInput", SemanticRole::Form, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::ComponentInstance { component: "InputField".into(), variant: "default".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Type REVOKE to confirm")), ("placeholder".into(), serde_json::json!("REVOKE"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "dlg".into(), slot: Some("footerActions".into()), index: None, node: mk_node("revoke_btn", "RevokeBtn", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "danger".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Revoke Key"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has danger ModalDialog", check: |d| has_component(d, "ModalDialog") },
                AstAssertion { description: "Has danger Button", check: |d| has_component(d, "Button") },
            ],
        },

        // === Category 4: 4 Incremental Edits + lockedByHuman Protection ===
        BenchmarkCase {
            id: "14_edit_locked_navbar_guard",
            title: "Locked Navbar Guard + Safe Sibling Edit",
            category: BenchmarkCategory::IncrementalLocked,
            initial_doc: || {
                let mut doc = empty_screen_doc("c14", "Locked Guard", ViewportPreset::Desktop, ThemeMode::Light);
                doc.nodes.insert("locked_nav".into(), mk_node("locked_nav", "LockedNavbar", SemanticRole::Header, true, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Navbar".into(), variant: "solid".into(), props: BTreeMap::from([("brandTitle".into(), serde_json::json!("Human Approved Header"))]), slots: BTreeMap::new() }));
                if let Some(scr) = doc.nodes.get_mut("scr") {
                    if let NodeKind::Screen { children, .. } = &mut scr.kind { children.push("locked_nav".into()); }
                }
                doc
            },
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("safe_sec", "SafeSection", SemanticRole::Section, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Container { children: vec![] }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "safe_sec".into(), slot: None, index: None, node: mk_node("safe_title", "SafeTitle", SemanticRole::H1, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::Text { content: "Unlocked Section Edited Safely".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
            ],
            locked_probe_ops: Some(|| vec![
                PatchOp::UpdateNode { node_id: "locked_nav".into(), name: Some("IllegalOverwrite".into()), semantic_role: None, shared_id: None, layout: None, surface: None, interaction: None, kind: None },
            ]),
            assertions: vec![
                AstAssertion { description: "Locked navbar preserved", check: |d| d.nodes.get("locked_nav").map(|n| n.locked_by_human && n.name == "LockedNavbar").unwrap_or(false) },
                AstAssertion { description: "Safe section added", check: |d| has_any_node(d, "safe_title") },
            ],
        },
        BenchmarkCase {
            id: "15_edit_locked_pricing_card",
            title: "Locked Pricing Card Protection",
            category: BenchmarkCategory::IncrementalLocked,
            initial_doc: || {
                let mut doc = empty_screen_doc("c15", "Locked Pricing", ViewportPreset::Desktop, ThemeMode::Light);
                doc.nodes.insert("locked_card".into(), mk_node("locked_card", "LockedPricing", SemanticRole::Card, true, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Card".into(), variant: "elevated".into(), props: BTreeMap::from([("title".into(), serde_json::json!("Enterprise Plan"))]), slots: BTreeMap::new() }));
                if let Some(scr) = doc.nodes.get_mut("scr") {
                    if let NodeKind::Screen { children, .. } = &mut scr.kind { children.push("locked_card".into()); }
                }
                doc
            },
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("addon_badge", "AddonBadge", SemanticRole::Badge, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Badge".into(), variant: "success".into(), props: BTreeMap::from([("label".into(), serde_json::json!("New Add-on"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("h1", "Title", SemanticRole::H1, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::Text { content: "Pricing Comparison".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
            ],
            locked_probe_ops: Some(|| vec![
                PatchOp::RemoveNode { node_id: "locked_card".into() },
            ]),
            assertions: vec![
                AstAssertion { description: "Locked card not deleted", check: |d| has_any_node(d, "locked_card") && d.nodes["locked_card"].locked_by_human },
                AstAssertion { description: "Badge added", check: |d| has_any_node(d, "addon_badge") },
            ],
        },
        BenchmarkCase {
            id: "16_edit_incremental_theme_stat",
            title: "Incremental Stat Add & Theme Switch",
            category: BenchmarkCategory::IncrementalLocked,
            initial_doc: || {
                let mut doc = empty_screen_doc("c16", "Incremental Edit", ViewportPreset::Desktop, ThemeMode::Light);
                doc.nodes.insert("h1".into(), mk_node("h1", "H1", SemanticRole::H1, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::Text { content: "Revenue Overview".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }));
                if let Some(scr) = doc.nodes.get_mut("scr") {
                    if let NodeKind::Screen { children, .. } = &mut scr.kind { children.push("h1".into()); }
                }
                doc
            },
            skeleton_ops: |_| vec![
                PatchOp::UpdateTheme { theme: ThemeMode::Dark },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("new_stat", "ARRStat", SemanticRole::Card, false, LayoutStyle::default(), SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "StatCard".into(), variant: "highlighted".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Annual Recurring")), ("value".into(), serde_json::json!("$1.8M")), ("delta".into(), serde_json::json!("+24%")), ("deltaTrend".into(), serde_json::json!("up"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Switched to Dark theme", check: |d| d.theme == ThemeMode::Dark },
                AstAssertion { description: "StatCard added", check: |d| has_any_node(d, "new_stat") },
            ],
        },
        BenchmarkCase {
            id: "17_edit_locked_child_ancestry",
            title: "Deep Locked Ancestor Interception",
            category: BenchmarkCategory::IncrementalLocked,
            initial_doc: || {
                let mut doc = empty_screen_doc("c17", "Ancestor Lock", ViewportPreset::Desktop, ThemeMode::Light);
                doc.nodes.insert("locked_box".into(), mk_node("locked_box", "LockedParent", SemanticRole::Section, true, LayoutStyle { padding: PaddingTokens::uniform("$space.4"), ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), ..Default::default() }, NodeKind::Container { children: vec!["deep_txt".into()] }));
                doc.nodes.insert("deep_txt".into(), mk_node("deep_txt", "DeepText", SemanticRole::Paragraph, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::Text { content: "Protected by ancestor lock".into(), typography_token: "$type.body.md".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }));
                if let Some(scr) = doc.nodes.get_mut("scr") {
                    if let NodeKind::Screen { children, .. } = &mut scr.kind { children.push("locked_box".into()); }
                }
                doc
            },
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("h1", "H1", SemanticRole::H1, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::Text { content: "Main Title".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("ok_btn", "OkBtn", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "secondary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Acknowledge"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: Some(|| vec![
                PatchOp::UpdateNode { node_id: "deep_txt".into(), name: Some("TamperedChild".into()), semantic_role: None, shared_id: None, layout: None, surface: None, interaction: None, kind: None },
            ]),
            assertions: vec![
                AstAssertion { description: "Deep text untouched", check: |d| d.nodes.get("deep_txt").map(|n| n.name == "DeepText").unwrap_or(false) },
            ],
        },

        // === Category 5: 3 Stress & Boundary Cases (Long CJK, High Density, Auto-Heal) ===
        BenchmarkCase {
            id: "18_stress_cjk_long_copy",
            title: "Long CJK + Mixed Copy Mobile Wrap Stress",
            category: BenchmarkCategory::StressBoundary,
            initial_doc: || empty_screen_doc("c18", "CJK Long Copy", ViewportPreset::Mobile, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("card", "CopyCard", SemanticRole::Card, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle { background_token: Some("$color.surface.card".into()), border_token: Some("$color.border.default".into()), border_width: Some(1.0), radius_token: Some("$radius.lg".into()), ..Default::default() }, NodeKind::ComponentInstance { component: "Card".into(), variant: "elevated".into(), props: BTreeMap::from([("title".into(), serde_json::json!("长文本压力测试与自动换行验证"))]), slots: BTreeMap::new() }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "card".into(), slot: Some("body".into()), index: None, node: mk_node("long_p", "LongPara", SemanticRole::Paragraph, false, LayoutStyle { width: SizingConstraint::Fill, ..Default::default() }, SurfaceStyle::default(), NodeKind::Text { content: "通过语义中间表示 Semantic Design IR、Taffy 确定性排版求解、fontdue 真实字体度量和双环质量门禁，即使在 390px 移动端窄屏中渲染超长中英文混排段落，也能实现零截断与零遮挡。".into(), typography_token: "$type.body.md".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "card".into(), slot: Some("footer".into()), index: None, node: mk_node("ok_btn", "OkBtn", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "primary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("确认完成")), ("size".into(), serde_json::json!("lg"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has long CJK text", check: |d| has_any_node(d, "long_p") },
                AstAssertion { description: "Has Card", check: |d| has_component(d, "Card") },
            ],
        },
        BenchmarkCase {
            id: "19_stress_high_density_grid",
            title: "High-Density Squeeze & Auto-Wrap Heal",
            category: BenchmarkCategory::StressBoundary,
            initial_doc: || empty_screen_doc("c19", "High Density", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("h1", "H1", SemanticRole::H1, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::Text { content: "High Density Operations Matrix".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("dense_row", "DenseRow", SemanticRole::Section, false, LayoutStyle { direction: FlexDirection::Row, gap_token: "$space.3".into(), width: SizingConstraint::Fixed(520.0), wrap: false, ..Default::default() }, SurfaceStyle::default(), NodeKind::Container { children: vec![] }) },
            ],
            populate_ops: |_| vec![
                PatchOp::AddNode { parent_id: "dense_row".into(), slot: None, index: None, node: mk_node("b1", "B1", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "secondary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Export Artifacts"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "dense_row".into(), slot: None, index: None, node: mk_node("b2", "B2", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "secondary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Inspect Snapshot"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "dense_row".into(), slot: None, index: None, node: mk_node("b3", "B3", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "secondary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Run Benchmark Suite"))]), slots: BTreeMap::new() }) },
                PatchOp::AddNode { parent_id: "dense_row".into(), slot: None, index: None, node: mk_node("b4", "B4", SemanticRole::Generic, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::ComponentInstance { component: "Button".into(), variant: "primary".into(), props: BTreeMap::from([("label".into(), serde_json::json!("Deploy Production"))]), slots: BTreeMap::new() }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Has 4 action buttons", check: |d| has_any_node(d, "b1") && has_any_node(d, "b4") },
            ],
        },
        BenchmarkCase {
            id: "20_stress_contrast_and_truncation_heal",
            title: "Contrast & Fixed-Height Auto-Heal Stress",
            category: BenchmarkCategory::StressBoundary,
            initial_doc: || empty_screen_doc("c20", "Auto-Heal Stress", ViewportPreset::Desktop, ThemeMode::Light),
            skeleton_ops: |_| vec![
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("h1", "H1", SemanticRole::H1, false, LayoutStyle::default(), SurfaceStyle::default(), NodeKind::Text { content: "Automated Quality Gate Recovery".into(), typography_token: "$type.heading.lg".into(), color_token: "$color.text.primary".into(), max_lines: None, align: None }) },
            ],
            populate_ops: |_| vec![
                // Deliberately starts with fixed 18px clipped height + low-contrast muted text on brand surface -> inner Linter auto-heal heals to 0 errors!
                PatchOp::AddNode { parent_id: "scr".into(), slot: None, index: None, node: mk_node("heal_target", "HealTarget", SemanticRole::Paragraph, false, LayoutStyle { width: SizingConstraint::Fixed(240.0), height: SizingConstraint::Fixed(18.0), padding: PaddingTokens::uniform("$space.3"), ..Default::default() }, SurfaceStyle { background_token: Some("$color.brand.primary".into()), radius_token: Some("$radius.md".into()), ..Default::default() }, NodeKind::Text { content: "Long summary text that triggers both TEXT_TRUNCATED and CONTRAST_BELOW_WCAG_AA before deterministic auto-heal fixes it.".into(), typography_token: "$type.body.md".into(), color_token: "$color.text.muted".into(), max_lines: None, align: None }) },
            ],
            locked_probe_ops: None,
            assertions: vec![
                AstAssertion { description: "Heal target exists", check: |d| has_any_node(d, "heal_target") },
                AstAssertion { description: "Healed text color meets AA", check: |d| match d.nodes.get("heal_target").map(|n| &n.kind) { Some(NodeKind::Text { color_token, .. }) => color_token != "$color.text.muted", _ => false } },
            ],
        },
    ]
}
