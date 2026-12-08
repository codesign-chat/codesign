use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ComponentCategory {
    Navigation,
    Input,
    DataDisplay,
    Feedback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PropKind {
    String,
    Boolean,
    Number,
    Enum,
    StringArray,
    TableColumns,
    TableRows,
    StepArray,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PropSpec {
    pub name: &'static str,
    pub kind: PropKind,
    pub required: bool,
    pub enum_values: &'static [&'static str],
    pub min_len: Option<usize>,
    pub max_len: Option<usize>,
    pub description: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotSpec {
    pub name: &'static str,
    pub max_children: usize,
    pub allowed_node_types: &'static [&'static str],
    pub description: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentSpec {
    pub name: &'static str,
    pub category: ComponentCategory,
    pub variants: &'static [&'static str],
    pub default_variant: &'static str,
    pub props: &'static [PropSpec],
    pub slots: &'static [SlotSpec],
    pub interactive: bool,
    pub compact_signature: &'static str,
    pub example_props_json: &'static str,
}

pub fn legacy_core_component_specs() -> Vec<ComponentSpec> {
    vec![
        ComponentSpec {
            name: "Navbar",
            category: ComponentCategory::Navigation,
            variants: &["solid", "transparent"],
            default_variant: "solid",
            props: &[
                PropSpec { name: "brandTitle", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(60), description: "Brand title text" },
                PropSpec { name: "sticky", kind: PropKind::Boolean, required: false, enum_values: &[], min_len: None, max_len: None, description: "Sticky top header" },
            ],
            slots: &[
                SlotSpec { name: "navItems", max_children: 6, allowed_node_types: &["ComponentInstance", "Text", "Container"], description: "Top navigation items (max 6)" },
                SlotSpec { name: "actions", max_children: 3, allowed_node_types: &["ComponentInstance", "Vector", "Media"], description: "Right-aligned actions (max 3)" },
            ],
            interactive: false,
            compact_signature: "Navbar(solid|transparent; props: brandTitle, sticky?; slots: navItems<=6, actions<=3)",
            example_props_json: r#"{"brandTitle":"Codesign Studio","sticky":true}"#,
        },
        ComponentSpec {
            name: "Sidebar",
            category: ComponentCategory::Navigation,
            variants: &["default", "compact"],
            default_variant: "default",
            props: &[
                PropSpec { name: "brandTitle", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(48), description: "Workspace brand label" },
                PropSpec { name: "activeItemId", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: None, description: "Active nav item identifier" },
            ],
            slots: &[
                SlotSpec { name: "groups", max_children: 12, allowed_node_types: &["Container", "ComponentInstance", "Text"], description: "Sidebar navigation groups" },
                SlotSpec { name: "footer", max_children: 2, allowed_node_types: &["ComponentInstance", "Container", "Text"], description: "Sidebar footer items (max 2)" },
            ],
            interactive: false,
            compact_signature: "Sidebar(default|compact; props: brandTitle, activeItemId?; slots: groups, footer<=2)",
            example_props_json: r#"{"brandTitle":"Analytics","activeItemId":"overview"}"#,
        },
        ComponentSpec {
            name: "Tabs",
            category: ComponentCategory::Navigation,
            variants: &["underline", "pill"],
            default_variant: "underline",
            props: &[
                PropSpec { name: "items", kind: PropKind::StringArray, required: true, enum_values: &[], min_len: Some(2), max_len: Some(8), description: "Tab item labels (2..8)" },
                PropSpec { name: "activeKey", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(40), description: "Currently active tab label/key" },
                PropSpec { name: "size", kind: PropKind::Enum, required: false, enum_values: &["sm", "md"], min_len: None, max_len: None, description: "Tab bar size" },
            ],
            slots: &[],
            interactive: true,
            compact_signature: "Tabs(underline|pill; props: items[], activeKey, size?=sm|md; no slots)",
            example_props_json: r#"{"items":["Overview","Funnels","Retention","Settings"],"activeKey":"Overview","size":"md"}"#,
        },
        ComponentSpec {
            name: "Button",
            category: ComponentCategory::Input,
            variants: &["primary", "secondary", "ghost", "danger"],
            default_variant: "primary",
            props: &[
                PropSpec { name: "label", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(48), description: "Single-line button text" },
                PropSpec { name: "size", kind: PropKind::Enum, required: false, enum_values: &["sm", "md", "lg"], min_len: None, max_len: None, description: "Button height/padding tier" },
                PropSpec { name: "icon", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: None, description: "Optional $icon.* key" },
                PropSpec { name: "disabled", kind: PropKind::Boolean, required: false, enum_values: &[], min_len: None, max_len: None, description: "Disabled state" },
            ],
            slots: &[],
            interactive: true,
            compact_signature: "Button(primary|secondary|ghost|danger; props: label, size?=sm|md|lg, icon?, disabled?)",
            example_props_json: r#"{"label":"Publish Changes","size":"md","icon":"$icon.sparkle"}"#,
        },
        ComponentSpec {
            name: "IconButton",
            category: ComponentCategory::Input,
            variants: &["primary", "secondary", "ghost", "danger"],
            default_variant: "ghost",
            props: &[
                PropSpec { name: "icon", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(6), max_len: Some(40), description: "$icon.* key" },
                PropSpec { name: "size", kind: PropKind::Enum, required: false, enum_values: &["sm", "md", "lg"], min_len: None, max_len: None, description: "Square hit-target size" },
                PropSpec { name: "ariaLabel", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(64), description: "Accessible label" },
                PropSpec { name: "disabled", kind: PropKind::Boolean, required: false, enum_values: &[], min_len: None, max_len: None, description: "Disabled state" },
            ],
            slots: &[],
            interactive: true,
            compact_signature: "IconButton(primary|secondary|ghost|danger; props: icon, size?=sm|md|lg, ariaLabel?)",
            example_props_json: r#"{"icon":"$icon.bell","size":"md","ariaLabel":"Notifications"}"#,
        },
        ComponentSpec {
            name: "InputField",
            category: ComponentCategory::Input,
            variants: &["default", "error", "disabled"],
            default_variant: "default",
            props: &[
                PropSpec { name: "label", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(64), description: "Field label" },
                PropSpec { name: "placeholder", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(80), description: "Placeholder text" },
                PropSpec { name: "value", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(160), description: "Current field value" },
                PropSpec { name: "helperText", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(120), description: "Hint or validation text" },
            ],
            slots: &[],
            interactive: true,
            compact_signature: "InputField(default|error|disabled; props: label, placeholder?, value?, helperText?)",
            example_props_json: r#"{"label":"Workspace Name","placeholder":"e.g. Acme Design","value":"Codesign Pro","helperText":"Visible to your team"}"#,
        },
        ComponentSpec {
            name: "SelectField",
            category: ComponentCategory::Input,
            variants: &["default", "error", "disabled"],
            default_variant: "default",
            props: &[
                PropSpec { name: "label", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(64), description: "Select field label" },
                PropSpec { name: "placeholder", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(64), description: "Placeholder text" },
                PropSpec { name: "value", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(64), description: "Selected option value" },
                PropSpec { name: "helperText", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(120), description: "Helper text" },
                PropSpec { name: "options", kind: PropKind::StringArray, required: false, enum_values: &[], min_len: Some(1), max_len: Some(20), description: "Selectable options" },
            ],
            slots: &[],
            interactive: true,
            compact_signature: "SelectField(default|error|disabled; props: label, placeholder?, value?, helperText?, options?[])",
            example_props_json: r#"{"label":"Data Region","value":"US-West (Oregon)","options":["US-West (Oregon)","EU-Central (Frankfurt)","AP-East (Tokyo)"]}"#,
        },
        ComponentSpec {
            name: "ToggleControl",
            category: ComponentCategory::Input,
            variants: &["switch", "checkbox", "radio"],
            default_variant: "switch",
            props: &[
                PropSpec { name: "label", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(80), description: "Control label" },
                PropSpec { name: "description", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(160), description: "Optional subtext" },
                PropSpec { name: "checked", kind: PropKind::Boolean, required: true, enum_values: &[], min_len: None, max_len: None, description: "Checked/active state" },
                PropSpec { name: "disabled", kind: PropKind::Boolean, required: false, enum_values: &[], min_len: None, max_len: None, description: "Disabled state" },
            ],
            slots: &[],
            interactive: true,
            compact_signature: "ToggleControl(switch|checkbox|radio; props: label, description?, checked, disabled?)",
            example_props_json: r#"{"label":"Auto-heal Linter Issues","description":"Run deterministic geometry fixes before commit","checked":true}"#,
        },
        ComponentSpec {
            name: "Card",
            category: ComponentCategory::DataDisplay,
            variants: &["elevated", "outlined", "subtle"],
            default_variant: "elevated",
            props: &[
                PropSpec { name: "title", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(80), description: "Card header title" },
                PropSpec { name: "subtitle", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(120), description: "Card header subtitle" },
                PropSpec { name: "padding", kind: PropKind::Enum, required: false, enum_values: &["sm", "md", "lg"], min_len: None, max_len: None, description: "Card padding scale" },
            ],
            slots: &[
                SlotSpec { name: "headerAction", max_children: 2, allowed_node_types: &["ComponentInstance", "Vector"], description: "Top-right header actions" },
                SlotSpec { name: "body", max_children: 16, allowed_node_types: &["Container", "ComponentInstance", "Text", "Media", "Vector", "BooleanGroup"], description: "Card body content" },
                SlotSpec { name: "footer", max_children: 4, allowed_node_types: &["Container", "ComponentInstance", "Text"], description: "Card footer items" },
            ],
            interactive: false,
            compact_signature: "Card(elevated|outlined|subtle; props: title?, subtitle?, padding?=sm|md|lg; slots: headerAction, body, footer)",
            example_props_json: r#"{"title":"Release Gate Status","subtitle":"Deterministic schema & WCAG verification","padding":"md"}"#,
        },
        ComponentSpec {
            name: "StatCard",
            category: ComponentCategory::DataDisplay,
            variants: &["default", "highlighted"],
            default_variant: "default",
            props: &[
                PropSpec { name: "label", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(48), description: "Metric label" },
                PropSpec { name: "value", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(32), description: "KPI display value" },
                PropSpec { name: "delta", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(24), description: "Delta percentage or diff" },
                PropSpec { name: "deltaTrend", kind: PropKind::Enum, required: false, enum_values: &["up", "down", "flat"], min_len: None, max_len: None, description: "Trend direction" },
                PropSpec { name: "icon", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(40), description: "Optional $icon.* key" },
            ],
            slots: &[],
            interactive: false,
            compact_signature: "StatCard(default|highlighted; props: label, value, delta?, deltaTrend?=up|down|flat, icon?)",
            example_props_json: r#"{"label":"Pass^3 Stability","value":"96.7%","delta":"+8.4%","deltaTrend":"up","icon":"$icon.check"}"#,
        },
        ComponentSpec {
            name: "DataTable",
            category: ComponentCategory::DataDisplay,
            variants: &["default", "compact"],
            default_variant: "default",
            props: &[
                PropSpec { name: "columns", kind: PropKind::TableColumns, required: true, enum_values: &[], min_len: Some(2), max_len: Some(8), description: "2..8 column headers" },
                PropSpec { name: "rows", kind: PropKind::TableRows, required: true, enum_values: &[], min_len: Some(1), max_len: Some(20), description: "1..20 data rows" },
                PropSpec { name: "striped", kind: PropKind::Boolean, required: false, enum_values: &[], min_len: None, max_len: None, description: "Alternating row tint" },
            ],
            slots: &[
                SlotSpec { name: "toolbar", max_children: 3, allowed_node_types: &["ComponentInstance", "Text", "Container"], description: "Top table toolbar controls (max 3)" },
            ],
            interactive: false,
            compact_signature: "DataTable(default|compact; props: columns[2..8], rows[1..20], striped?; slots: toolbar<=3)",
            example_props_json: r#"{"columns":["Page Case","Schema","Linter","Pass^3"],"rows":[["SaaS Overview","100%","0 err","PASS"],["Checkout Modal","100%","0 err","PASS"]],"striped":true}"#,
        },
        ComponentSpec {
            name: "ListItem",
            category: ComponentCategory::DataDisplay,
            variants: &["default", "interactive"],
            default_variant: "default",
            props: &[
                PropSpec { name: "title", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(80), description: "Primary row title" },
                PropSpec { name: "subtitle", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(120), description: "Secondary description" },
                PropSpec { name: "metaText", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(40), description: "Right-side timestamp or meta" },
                PropSpec { name: "icon", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(40), description: "Optional $icon.* key" },
            ],
            slots: &[
                SlotSpec { name: "trailing", max_children: 2, allowed_node_types: &["ComponentInstance", "Text", "Vector"], description: "Trailing badges/buttons (max 2)" },
            ],
            interactive: false,
            compact_signature: "ListItem(default|interactive; props: title, subtitle?, metaText?, icon?; slots: trailing<=2)",
            example_props_json: r#"{"title":"Yjs Transaction Synced","subtitle":"Merged 6 ops in single undo step","metaText":"2m ago","icon":"$icon.check"}"#,
        },
        ComponentSpec {
            name: "Badge",
            category: ComponentCategory::DataDisplay,
            variants: &["info", "success", "warning", "danger", "neutral"],
            default_variant: "info",
            props: &[
                PropSpec { name: "label", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(32), description: "Badge pill text" },
                PropSpec { name: "dot", kind: PropKind::Boolean, required: false, enum_values: &[], min_len: None, max_len: None, description: "Show leading status dot" },
            ],
            slots: &[],
            interactive: false,
            compact_signature: "Badge(info|success|warning|danger|neutral; props: label, dot?)",
            example_props_json: r#"{"label":"WCAG AA","dot":true}"#,
        },
        ComponentSpec {
            name: "AlertBanner",
            category: ComponentCategory::Feedback,
            variants: &["info", "success", "warning", "danger"],
            default_variant: "info",
            props: &[
                PropSpec { name: "title", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(80), description: "Banner headline" },
                PropSpec { name: "description", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(220), description: "Banner message body" },
            ],
            slots: &[
                SlotSpec { name: "action", max_children: 1, allowed_node_types: &["ComponentInstance"], description: "Single inline action button (max 1)" },
            ],
            interactive: false,
            compact_signature: "AlertBanner(info|success|warning|danger; props: title, description?; slots: action<=1)",
            example_props_json: r#"{"title":"Zero Geometry Violations","description":"All 15 semantic components verified via Taffy & fontdue."}"#,
        },
        ComponentSpec {
            name: "ModalDialog",
            category: ComponentCategory::Feedback,
            variants: &["default", "info", "success", "warning", "danger"],
            default_variant: "default",
            props: &[
                PropSpec { name: "title", kind: PropKind::String, required: true, enum_values: &[], min_len: Some(1), max_len: Some(80), description: "Dialog title" },
                PropSpec { name: "description", kind: PropKind::String, required: false, enum_values: &[], min_len: None, max_len: Some(200), description: "Dialog subtitle" },
                PropSpec { name: "width", kind: PropKind::Number, required: false, enum_values: &[], min_len: None, max_len: None, description: "Optional width override (320..720)" },
            ],
            slots: &[
                SlotSpec { name: "body", max_children: 12, allowed_node_types: &["Container", "ComponentInstance", "Text"], description: "Modal form or body content" },
                SlotSpec { name: "footerActions", max_children: 2, allowed_node_types: &["ComponentInstance"], description: "Primary/secondary footer buttons (max 2)" },
            ],
            interactive: false,
            compact_signature: "ModalDialog(default|info|success|warning|danger; props: title, description?, width?; slots: body, footerActions<=2)",
            example_props_json: r#"{"title":"Confirm Deployment","description":"Publish revision to production CDN.","width":480}"#,
        },
    ]
}

pub fn component_registry() -> Vec<ComponentSpec> {
    crate::registry::global_registry()
        .read()
        .unwrap()
        .all_specs()
}

pub fn resolve_component(name: &str) -> Option<ComponentSpec> {
    crate::registry::get_component_plugin(name).map(|p| p.spec())
}

pub fn all_component_names() -> Vec<&'static str> {
    crate::registry::global_registry()
        .read()
        .unwrap()
        .all_plugins()
        .into_iter()
        .map(|p| p.name())
        .collect()
}

pub fn component_is_interactive(name: &str, variant: &str) -> bool {
    if name == "ListItem" && variant == "interactive" {
        return true;
    }
    resolve_component(name).map(|c| c.interactive).unwrap_or(false)
}

pub fn get_str_prop<'a>(props: &'a BTreeMap<String, serde_json::Value>, key: &str) -> Option<&'a str> {
    props.get(key).and_then(|v| v.as_str())
}

pub fn get_bool_prop(props: &BTreeMap<String, serde_json::Value>, key: &str) -> Option<bool> {
    props.get(key).and_then(|v| v.as_bool())
}

pub fn get_f32_prop(props: &BTreeMap<String, serde_json::Value>, key: &str) -> Option<f32> {
    props.get(key).and_then(|v| v.as_f64()).map(|n| n as f32)
}

pub fn get_str_array_prop(props: &BTreeMap<String, serde_json::Value>, key: &str) -> Vec<String> {
    props
        .get(key)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default()
}
