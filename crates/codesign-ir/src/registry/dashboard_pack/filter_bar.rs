use crate::components::{
    get_f32_prop, get_str_prop, ComponentCategory, ComponentSpec, PropKind, PropSpec, SlotSpec,
};
use crate::registry::plugin::{
    prim_container, prim_text, ComponentPack, ComponentPlugin, ExpandedPrimitiveTree, LinterMeta,
};
use crate::schema::{
    AlignItems, DesignDocument, DesignNode, FlexDirection, JustifyContent, LayoutMode,
    LayoutStyle, NodeKind, PaddingTokens, SemanticRole, SizingConstraint, SurfaceStyle,
};
use std::collections::BTreeMap;

pub struct FilterBarPlugin;

static PROPS: &[PropSpec] = &[
    PropSpec {
        name: "searchPlaceholder",
        kind: PropKind::String,
        required: false,
        enum_values: &[],
        min_len: None,
        max_len: Some(80),
        description: "Search input placeholder text",
    },
    PropSpec {
        name: "activeFilterCount",
        kind: PropKind::Number,
        required: false,
        enum_values: &[],
        min_len: None,
        max_len: None,
        description: "Number of active filters",
    },
];

static SLOTS: &[SlotSpec] = &[
    SlotSpec {
        name: "filters",
        max_children: 6,
        allowed_node_types: &["ComponentInstance", "Container", "Text"],
        description: "Filter dropdowns or chips (max 6)",
    },
    SlotSpec {
        name: "actions",
        max_children: 3,
        allowed_node_types: &["ComponentInstance", "Vector"],
        description: "Right-aligned toolbar actions (max 3)",
    },
];

impl ComponentPlugin for FilterBarPlugin {
    fn name(&self) -> &'static str {
        "FilterBar"
    }

    fn pack(&self) -> ComponentPack {
        ComponentPack::Dashboard
    }

    fn tags(&self) -> &'static [&'static str] {
        &["filter", "search", "toolbar", "query", "table", "筛选", "筛选栏", "搜索栏", "工具栏"]
    }

    fn when_to_use(&self) -> &'static str {
        "Combine search input, filter controls, active filter count, and toolbar actions above a list or DataTable."
    }

    fn when_not_to_use(&self) -> Option<&'static str> {
        Some("Do not use for top-level page navigation; use Navbar.")
    }

    fn spec(&self) -> ComponentSpec {
        ComponentSpec {
            name: "FilterBar",
            category: ComponentCategory::Input,
            variants: &["default", "subtle"],
            default_variant: "default",
            props: PROPS,
            slots: SLOTS,
            interactive: true,
            compact_signature: "FilterBar(default|subtle; props: searchPlaceholder?, activeFilterCount?; slots: filters<=6, actions<=3)",
            example_props_json: r#"{"searchPlaceholder":"Search deployments...","activeFilterCount":2}"#,
        }
    }

    fn linter_meta(&self) -> LinterMeta {
        LinterMeta {
            min_touch_target_px: Some(44.0),
            min_width_px: Some(200.0),
            requires_contrast_check: true,
            is_landmark_region: true,
        }
    }

    fn example_node(&self) -> DesignNode {
        let props: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(self.spec().example_props_json).unwrap_or_default();
        DesignNode {
            id: "ex_filterbar".to_string(),
            name: "Example FilterBar".to_string(),
            semantic_role: SemanticRole::Toolbar,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Row,
                width: SizingConstraint::Fill,
                height: SizingConstraint::Hug,
                min_height: Some(44.0),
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
                component: "FilterBar".to_string(),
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

        let placeholder = get_str_prop(props, "searchPlaceholder").unwrap_or("Search...");
        let active_count = get_f32_prop(props, "activeFilterCount").unwrap_or(0.0) as u32;

        let search_id = format!("{root_id}__search");
        let search_txt_id = format!("{search_id}__txt");
        nodes.insert(
            search_txt_id.clone(),
            prim_text(
                search_txt_id.clone(),
                "Search Placeholder",
                placeholder,
                "$type.body.md",
                "$color.text.muted",
            ),
        );
        nodes.insert(
            search_id.clone(),
            prim_container(
                search_id.clone(),
                "Search Input",
                LayoutStyle {
                    mode: LayoutMode::Flex,
                    direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    padding: PaddingTokens {
                        top: "$space.2".to_string(),
                        right: "$space.3".to_string(),
                        bottom: "$space.2".to_string(),
                        left: "$space.3".to_string(),
                    },
                    width: SizingConstraint::Hug,
                    height: SizingConstraint::Hug,
                    min_width: Some(160.0),
                    min_height: Some(44.0),
                    ..Default::default()
                },
                SurfaceStyle {
                    background_token: Some("$color.surface.subtle".to_string()),
                    border_token: Some("$color.border.default".to_string()),
                    border_width: Some(1.0),
                    radius_token: Some("$radius.sm".to_string()),
                    ..Default::default()
                },
                vec![search_txt_id],
            ),
        );

        let mut children = vec![search_id];

        if active_count > 0 {
            let badge_id = format!("{root_id}__count");
            let badge_txt_id = format!("{badge_id}__txt");
            nodes.insert(
                badge_txt_id.clone(),
                prim_text(
                    badge_txt_id.clone(),
                    "Active Filters",
                    format!("{active_count} active"),
                    "$type.caption",
                    "$color.brand.text",
                ),
            );
            nodes.insert(
                badge_id.clone(),
                prim_container(
                    badge_id.clone(),
                    "Active Filter Count",
                    LayoutStyle {
                        mode: LayoutMode::Flex,
                        direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        padding: PaddingTokens {
                            top: "$space.1".to_string(),
                            right: "$space.2".to_string(),
                            bottom: "$space.1".to_string(),
                            left: "$space.2".to_string(),
                        },
                        width: SizingConstraint::Hug,
                        height: SizingConstraint::Hug,
                        ..Default::default()
                    },
                    SurfaceStyle {
                        background_token: Some("$color.brand.soft".to_string()),
                        radius_token: Some("$radius.full".to_string()),
                        ..Default::default()
                    },
                    vec![badge_txt_id],
                ),
            );
            children.push(badge_id);
        }

        if let Some(f_children) = slots.get("filters") {
            children.extend(f_children.iter().cloned());
        }
        if let Some(a_children) = slots.get("actions") {
            children.extend(a_children.iter().cloned());
        }

        let mut root_layout = instance.layout.clone();
        root_layout.mode = LayoutMode::Flex;
        root_layout.direction = FlexDirection::Row;
        root_layout.wrap = true;
        root_layout.align_items = AlignItems::Center;
        root_layout.justify_content = JustifyContent::SpaceBetween;
        if root_layout.gap_token == "$space.0" {
            root_layout.gap_token = "$space.3".to_string();
        }
        if root_layout.padding.top == "$space.0" && root_layout.padding.left == "$space.0" {
            root_layout.padding = PaddingTokens {
                top: "$space.2".to_string(),
                right: "$space.3".to_string(),
                bottom: "$space.2".to_string(),
                left: "$space.3".to_string(),
            };
        }
        root_layout.min_height = Some(root_layout.min_height.unwrap_or(44.0).max(44.0));

        nodes.insert(
            root_id.clone(),
            prim_container(
                root_id.clone(),
                instance.name.clone(),
                root_layout,
                instance.surface.clone(),
                children,
            ),
        );

        ExpandedPrimitiveTree { root_id, nodes }
    }
}
