use crate::components::{get_str_array_prop, get_str_prop, legacy_core_component_specs, ComponentSpec};
use crate::registry::plugin::{
    prim_container, prim_text, ComponentPack, ComponentPlugin, ExpandedPrimitiveTree, LinterMeta,
};
use crate::schema::{
    DesignDocument, DesignNode, FlexDirection, LayoutMode, LayoutStyle, NodeKind, PaddingTokens,
    SemanticRole, SizingConstraint, SurfaceStyle,
};
use std::collections::BTreeMap;
use std::sync::Arc;

struct CoreMeta {
    name: &'static str,
    tags: &'static [&'static str],
    when_to_use: &'static str,
    when_not_to_use: Option<&'static str>,
    min_touch: Option<f32>,
    is_landmark: bool,
    role: SemanticRole,
}

const CORE_METAS: &[CoreMeta] = &[
    CoreMeta {
        name: "Navbar",
        tags: &["navbar", "header", "navigation", "topbar", "导航栏", "顶部导航"],
        when_to_use: "Top-level horizontal application header with brand title, nav links, and actions.",
        when_not_to_use: Some("Do not use for vertical side navigation; use Sidebar."),
        min_touch: None,
        is_landmark: true,
        role: SemanticRole::Header,
    },
    CoreMeta {
        name: "Sidebar",
        tags: &["sidebar", "navigation", "drawer", "menu", "侧边栏", "菜单"],
        when_to_use: "Persistent vertical workspace navigation rail with grouped links and footer.",
        when_not_to_use: Some("Do not use inside mobile cards; use Tabs or Navbar."),
        min_touch: None,
        is_landmark: true,
        role: SemanticRole::Nav,
    },
    CoreMeta {
        name: "Tabs",
        tags: &["tabs", "segmented", "switcher", "navigation", "选项卡", "标签页"],
        when_to_use: "Switch between 2-8 peer views or sections within the same page context.",
        when_not_to_use: Some("Do not use for multi-step workflows; use Stepper."),
        min_touch: Some(44.0),
        is_landmark: false,
        role: SemanticRole::Nav,
    },
    CoreMeta {
        name: "Button",
        tags: &["button", "cta", "action", "submit", "按钮", "操作"],
        when_to_use: "Trigger a primary, secondary, ghost, or destructive user action.",
        when_not_to_use: Some("Do not use for icon-only actions; use IconButton."),
        min_touch: Some(44.0),
        is_landmark: false,
        role: SemanticRole::Generic,
    },
    CoreMeta {
        name: "IconButton",
        tags: &["iconbutton", "icon", "action", "toolbar", "图标按钮"],
        when_to_use: "Compact square icon-only action button in toolbars or headers.",
        when_not_to_use: Some("Do not use for primary CTAs with text; use Button."),
        min_touch: Some(44.0),
        is_landmark: false,
        role: SemanticRole::Generic,
    },
    CoreMeta {
        name: "InputField",
        tags: &["input", "textfield", "form", "search", "输入框", "表单"],
        when_to_use: "Single-line text input with label, placeholder, and validation helper text.",
        when_not_to_use: Some("Do not use for fixed enum choices; use SelectField."),
        min_touch: Some(44.0),
        is_landmark: false,
        role: SemanticRole::Form,
    },
    CoreMeta {
        name: "SelectField",
        tags: &["select", "dropdown", "picker", "form", "下拉选择", "选择器"],
        when_to_use: "Select one option from a predefined list of choices.",
        when_not_to_use: Some("Do not use for binary on/off state; use ToggleControl."),
        min_touch: Some(44.0),
        is_landmark: false,
        role: SemanticRole::Form,
    },
    CoreMeta {
        name: "ToggleControl",
        tags: &["toggle", "switch", "checkbox", "radio", "开关", "复选框"],
        when_to_use: "Binary switch, checkbox, or radio selection with label and optional description.",
        when_not_to_use: Some("Do not use to trigger navigation; use Button or Tabs."),
        min_touch: Some(44.0),
        is_landmark: false,
        role: SemanticRole::Form,
    },
    CoreMeta {
        name: "Card",
        tags: &["card", "panel", "container", "surface", "卡片", "容器"],
        when_to_use: "Structured surface container with optional title, subtitle, headerAction, body, and footer slots.",
        when_not_to_use: Some("Do not use for single KPI metrics; use StatCard."),
        min_touch: None,
        is_landmark: true,
        role: SemanticRole::Card,
    },
    CoreMeta {
        name: "StatCard",
        tags: &["stat", "kpi", "metric", "analytics", "指标卡", "数据卡片"],
        when_to_use: "Display a single KPI metric value, label, and trend delta.",
        when_not_to_use: Some("Do not use for multi-row tabular data; use DataTable."),
        min_touch: None,
        is_landmark: false,
        role: SemanticRole::Card,
    },
    CoreMeta {
        name: "DataTable",
        tags: &["table", "grid", "rows", "columns", "data", "表格", "数据表"],
        when_to_use: "Structured multi-column, multi-row dataset with optional toolbar.",
        when_not_to_use: Some("Do not use for simple activity feeds; use ListItem."),
        min_touch: None,
        is_landmark: true,
        role: SemanticRole::List,
    },
    CoreMeta {
        name: "ListItem",
        tags: &["list", "row", "feed", "item", "列表项", "条目"],
        when_to_use: "Single feed or list row with title, subtitle, metaText, icon, and trailing slot.",
        when_not_to_use: Some("Do not use for multi-column comparisons; use DataTable."),
        min_touch: Some(44.0),
        is_landmark: false,
        role: SemanticRole::List,
    },
    CoreMeta {
        name: "Badge",
        tags: &["badge", "tag", "pill", "status", "徽章", "标签"],
        when_to_use: "Compact status or category pill with optional leading status dot.",
        when_not_to_use: Some("Do not use as a clickable CTA; use Button."),
        min_touch: None,
        is_landmark: false,
        role: SemanticRole::Badge,
    },
    CoreMeta {
        name: "AlertBanner",
        tags: &["alert", "banner", "notice", "callout", "warning", "警告横幅", "提示"],
        when_to_use: "Inline status callout banner with title, description, and optional action button.",
        when_not_to_use: Some("Do not use for blocking confirmations; use ModalDialog."),
        min_touch: None,
        is_landmark: true,
        role: SemanticRole::Generic,
    },
    CoreMeta {
        name: "ModalDialog",
        tags: &["modal", "dialog", "confirm", "overlay", "弹窗", "对话框"],
        when_to_use: "Focused overlay dialog for confirmations or short forms with body and footerActions.",
        when_not_to_use: Some("Do not use for passive inline notices; use AlertBanner."),
        min_touch: None,
        is_landmark: true,
        role: SemanticRole::Dialog,
    },
];

pub struct CoreComponentPlugin {
    spec: ComponentSpec,
    meta: &'static CoreMeta,
}

impl ComponentPlugin for CoreComponentPlugin {
    fn name(&self) -> &'static str {
        self.spec.name
    }

    fn pack(&self) -> ComponentPack {
        ComponentPack::Core
    }

    fn tags(&self) -> &'static [&'static str] {
        self.meta.tags
    }

    fn when_to_use(&self) -> &'static str {
        self.meta.when_to_use
    }

    fn when_not_to_use(&self) -> Option<&'static str> {
        self.meta.when_not_to_use
    }

    fn spec(&self) -> ComponentSpec {
        self.spec.clone()
    }

    fn linter_meta(&self) -> LinterMeta {
        LinterMeta {
            min_touch_target_px: self.meta.min_touch,
            min_width_px: None,
            requires_contrast_check: true,
            is_landmark_region: self.meta.is_landmark,
        }
    }

    fn example_node(&self) -> DesignNode {
        let props: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(self.spec.example_props_json).unwrap_or_default();
        let slug = self.spec.name.to_ascii_lowercase();
        let width = match self.spec.name {
            "Button" | "IconButton" | "Badge" => SizingConstraint::Hug,
            _ => SizingConstraint::Fill,
        };
        let mut props = props;
        if self.spec.name == "Button" {
            props.insert("size".to_string(), serde_json::json!("lg"));
        } else if self.spec.name == "ModalDialog" {
            props.remove("width");
        }
        let surface = match self.spec.name {
            "Card" | "StatCard" | "ModalDialog" => SurfaceStyle {
                background_token: Some("$color.surface.card".to_string()),
                border_token: Some("$color.border.default".to_string()),
                border_width: Some(1.0),
                radius_token: Some("$radius.lg".to_string()),
                ..Default::default()
            },
            _ => SurfaceStyle::default(),
        };
        DesignNode {
            id: format!("ex_{slug}"),
            name: format!("Example {}", self.spec.name),
            semantic_role: self.meta.role.clone(),
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Column,
                width,
                height: SizingConstraint::Hug,
                min_height: self.meta.min_touch,
                ..Default::default()
            },
            surface,
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: self.spec.name.to_string(),
                variant: self.spec.default_variant.to_string(),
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
        let (props, slots) = match &instance.kind {
            NodeKind::ComponentInstance { props, slots, .. } => (props, slots),
            _ => {
                nodes.insert(
                    root_id.clone(),
                    prim_container(
                        root_id.clone(),
                        instance.name.clone(),
                        instance.layout.clone(),
                        instance.surface.clone(),
                        vec![],
                    ),
                );
                return ExpandedPrimitiveTree { root_id, nodes };
            }
        };

        let mut children = Vec::new();
        if let Some(title) = get_str_prop(props, "brandTitle")
            .or_else(|| get_str_prop(props, "title"))
            .or_else(|| get_str_prop(props, "label"))
        {
            let tid = format!("{root_id}__title");
            let color = if self.spec.name == "Button"
                && matches!(
                    &instance.kind,
                    NodeKind::ComponentInstance { variant, .. } if variant == "primary" || variant == "danger"
                ) {
                "$color.text.onBrand"
            } else {
                "$color.text.primary"
            };
            nodes.insert(
                tid.clone(),
                prim_text(tid.clone(), "Title", title, "$type.body.md", color),
            );
            children.push(tid);
        } else if let Some(items) = Some(get_str_array_prop(props, "items")).filter(|v| !v.is_empty()) {
            for (idx, item) in items.iter().enumerate() {
                let tid = format!("{root_id}__item_{idx}");
                nodes.insert(
                    tid.clone(),
                    prim_text(tid.clone(), item, item, "$type.body.md", "$color.text.primary"),
                );
                children.push(tid);
            }
        }

        if let Some(sub) = get_str_prop(props, "subtitle")
            .or_else(|| get_str_prop(props, "description"))
            .or_else(|| get_str_prop(props, "value"))
        {
            let sid = format!("{root_id}__sub");
            nodes.insert(
                sid.clone(),
                prim_text(sid.clone(), "Subtitle", sub, "$type.caption", "$color.text.secondary"),
            );
            children.push(sid);
        }

        for slot_children in slots.values() {
            children.extend(slot_children.iter().cloned());
        }

        let mut layout = instance.layout.clone();
        if layout.padding.top == "$space.0" && layout.padding.left == "$space.0" {
            layout.padding = PaddingTokens {
                top: "$space.3".to_string(),
                right: "$space.4".to_string(),
                bottom: "$space.3".to_string(),
                left: "$space.4".to_string(),
            };
        }

        nodes.insert(
            root_id.clone(),
            prim_container(
                root_id.clone(),
                instance.name.clone(),
                layout,
                instance.surface.clone(),
                children,
            ),
        );

        ExpandedPrimitiveTree { root_id, nodes }
    }
}

pub fn core_plugins() -> Vec<Arc<dyn ComponentPlugin>> {
    let specs = legacy_core_component_specs();
    specs
        .into_iter()
        .map(|spec| {
            let meta = CORE_METAS
                .iter()
                .find(|m| m.name == spec.name)
                .expect("every core component must have CoreMeta");
            Arc::new(CoreComponentPlugin { spec, meta }) as Arc<dyn ComponentPlugin>
        })
        .collect()
}
