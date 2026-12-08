use crate::components::{
    get_bool_prop, get_f32_prop, get_str_prop, ComponentCategory, ComponentSpec, PropKind, PropSpec,
};
use crate::registry::plugin::{
    prim_container, prim_text, ComponentPack, ComponentPlugin, ExpandedPrimitiveTree, LinterMeta,
};
use crate::schema::{
    AlignItems, DesignDocument, DesignNode, FlexDirection, JustifyContent, LayoutMode,
    LayoutStyle, NodeKind, PaddingTokens, SemanticRole, SizingConstraint, SurfaceStyle,
};
use std::collections::BTreeMap;

pub struct PaginationPlugin;

static PROPS: &[PropSpec] = &[
    PropSpec {
        name: "currentPage",
        kind: PropKind::Number,
        required: true,
        enum_values: &[],
        min_len: None,
        max_len: None,
        description: "Current active 1-based page number",
    },
    PropSpec {
        name: "totalPages",
        kind: PropKind::Number,
        required: true,
        enum_values: &[],
        min_len: None,
        max_len: None,
        description: "Total page count (>= 1)",
    },
    PropSpec {
        name: "showPageSize",
        kind: PropKind::Boolean,
        required: false,
        enum_values: &[],
        min_len: None,
        max_len: None,
        description: "Show page-size indicator pill",
    },
    PropSpec {
        name: "size",
        kind: PropKind::Enum,
        required: false,
        enum_values: &["sm", "md"],
        min_len: None,
        max_len: None,
        description: "Control height tier",
    },
];

impl ComponentPlugin for PaginationPlugin {
    fn name(&self) -> &'static str {
        "Pagination"
    }

    fn pack(&self) -> ComponentPack {
        ComponentPack::Dashboard
    }

    fn tags(&self) -> &'static [&'static str] {
        &["pagination", "pager", "pages", "table", "navigation", "分页", "分页器", "翻页"]
    }

    fn when_to_use(&self) -> &'static str {
        "Navigate across multi-page tables or search results with previous/next controls and page counts."
    }

    fn when_not_to_use(&self) -> Option<&'static str> {
        Some("Do not use for multi-step wizard flows; use Stepper.")
    }

    fn spec(&self) -> ComponentSpec {
        ComponentSpec {
            name: "Pagination",
            category: ComponentCategory::Navigation,
            variants: &["default", "compact"],
            default_variant: "default",
            props: PROPS,
            slots: &[],
            interactive: true,
            compact_signature: "Pagination(default|compact; props: currentPage, totalPages, showPageSize?, size?=sm|md)",
            example_props_json: r#"{"currentPage":2,"totalPages":12,"showPageSize":true,"size":"md"}"#,
        }
    }

    fn linter_meta(&self) -> LinterMeta {
        LinterMeta {
            min_touch_target_px: Some(44.0),
            min_width_px: Some(160.0),
            requires_contrast_check: true,
            is_landmark_region: true,
        }
    }

    fn example_node(&self) -> DesignNode {
        let props: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(self.spec().example_props_json).unwrap_or_default();
        DesignNode {
            id: "ex_pagination".to_string(),
            name: "Example Pagination".to_string(),
            semantic_role: SemanticRole::Nav,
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
                component: "Pagination".to_string(),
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
        let props = match &instance.kind {
            NodeKind::ComponentInstance { props, .. } => props,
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

        let current = get_f32_prop(props, "currentPage").unwrap_or(1.0).max(1.0) as u32;
        let total = get_f32_prop(props, "totalPages").unwrap_or(1.0).max(1.0) as u32;
        let show_ps = get_bool_prop(props, "showPageSize").unwrap_or(false);
        let size = get_str_prop(props, "size").unwrap_or("md");
        let btn_h = if size == "sm" { 44.0 } else { 44.0 };

        let prev_id = format!("{root_id}__prev");
        let prev_txt_id = format!("{prev_id}__txt");
        nodes.insert(
            prev_txt_id.clone(),
            prim_text(prev_txt_id.clone(), "Prev", "Prev", "$type.body.md", "$color.text.primary"),
        );
        nodes.insert(
            prev_id.clone(),
            prim_container(
                prev_id.clone(),
                "Prev Button",
                LayoutStyle {
                    mode: LayoutMode::Flex,
                    direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: PaddingTokens {
                        top: "$space.2".to_string(),
                        right: "$space.3".to_string(),
                        bottom: "$space.2".to_string(),
                        left: "$space.3".to_string(),
                    },
                    width: SizingConstraint::Hug,
                    height: SizingConstraint::Hug,
                    min_width: Some(44.0),
                    min_height: Some(btn_h),
                    ..Default::default()
                },
                SurfaceStyle {
                    background_token: Some("$color.surface.subtle".to_string()),
                    border_token: Some("$color.border.default".to_string()),
                    border_width: Some(1.0),
                    radius_token: Some("$radius.sm".to_string()),
                    ..Default::default()
                },
                vec![prev_txt_id],
            ),
        );

        let info_id = format!("{root_id}__info");
        nodes.insert(
            info_id.clone(),
            prim_text(
                info_id.clone(),
                "Page Info",
                format!("Page {current} / {total}"),
                "$type.body.md",
                "$color.text.secondary",
            ),
        );

        let next_id = format!("{root_id}__next");
        let next_txt_id = format!("{next_id}__txt");
        nodes.insert(
            next_txt_id.clone(),
            prim_text(next_txt_id.clone(), "Next", "Next", "$type.body.md", "$color.text.onBrand"),
        );
        nodes.insert(
            next_id.clone(),
            prim_container(
                next_id.clone(),
                "Next Button",
                LayoutStyle {
                    mode: LayoutMode::Flex,
                    direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: PaddingTokens {
                        top: "$space.2".to_string(),
                        right: "$space.3".to_string(),
                        bottom: "$space.2".to_string(),
                        left: "$space.3".to_string(),
                    },
                    width: SizingConstraint::Hug,
                    height: SizingConstraint::Hug,
                    min_width: Some(44.0),
                    min_height: Some(btn_h),
                    ..Default::default()
                },
                SurfaceStyle {
                    background_token: Some("$color.brand.primary".to_string()),
                    radius_token: Some("$radius.sm".to_string()),
                    ..Default::default()
                },
                vec![next_txt_id],
            ),
        );

        let mut children = vec![prev_id, info_id, next_id];
        if show_ps {
            let ps_id = format!("{root_id}__pagesize");
            nodes.insert(
                ps_id.clone(),
                prim_text(ps_id.clone(), "Page Size", "10 / page", "$type.caption", "$color.text.muted"),
            );
            children.push(ps_id);
        }

        let mut root_layout = instance.layout.clone();
        root_layout.mode = LayoutMode::Flex;
        root_layout.direction = FlexDirection::Row;
        root_layout.wrap = true;
        root_layout.align_items = AlignItems::Center;
        root_layout.justify_content = JustifyContent::SpaceBetween;
        if root_layout.gap_token == "$space.0" {
            root_layout.gap_token = "$space.2".to_string();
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
