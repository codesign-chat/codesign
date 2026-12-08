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

pub struct ProgressBarPlugin;

static PROPS: &[PropSpec] = &[
    PropSpec {
        name: "label",
        kind: PropKind::String,
        required: true,
        enum_values: &[],
        min_len: Some(1),
        max_len: Some(64),
        description: "Progress bar label",
    },
    PropSpec {
        name: "value",
        kind: PropKind::Number,
        required: true,
        enum_values: &[],
        min_len: None,
        max_len: None,
        description: "Completion percentage (0..100)",
    },
    PropSpec {
        name: "showPercent",
        kind: PropKind::Boolean,
        required: false,
        enum_values: &[],
        min_len: None,
        max_len: None,
        description: "Display numeric percentage",
    },
    PropSpec {
        name: "tone",
        kind: PropKind::Enum,
        required: false,
        enum_values: &["brand", "success", "warning", "danger"],
        min_len: None,
        max_len: None,
        description: "Semantic fill tone",
    },
];

impl ComponentPlugin for ProgressBarPlugin {
    fn name(&self) -> &'static str {
        "ProgressBar"
    }

    fn pack(&self) -> ComponentPack {
        ComponentPack::Dashboard
    }

    fn tags(&self) -> &'static [&'static str] {
        &["progress", "meter", "bar", "completion", "quota", "进度条", "进度", "百分比"]
    }

    fn when_to_use(&self) -> &'static str {
        "Visualize deterministic task completion, quota usage, or upload progress from 0 to 100%."
    }

    fn when_not_to_use(&self) -> Option<&'static str> {
        Some("Do not use for multi-step workflows with titles; use Stepper.")
    }

    fn spec(&self) -> ComponentSpec {
        ComponentSpec {
            name: "ProgressBar",
            category: ComponentCategory::Feedback,
            variants: &["default", "compact"],
            default_variant: "default",
            props: PROPS,
            slots: &[],
            interactive: false,
            compact_signature: "ProgressBar(default|compact; props: label, value(0-100), showPercent?, tone?=brand|success|warning|danger)",
            example_props_json: r#"{"label":"Design Token Coverage","value":86,"showPercent":true,"tone":"success"}"#,
        }
    }

    fn linter_meta(&self) -> LinterMeta {
        LinterMeta {
            min_touch_target_px: None,
            min_width_px: Some(120.0),
            requires_contrast_check: true,
            is_landmark_region: false,
        }
    }

    fn example_node(&self) -> DesignNode {
        let props: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(self.spec().example_props_json).unwrap_or_default();
        DesignNode {
            id: "ex_progressbar".to_string(),
            name: "Example ProgressBar".to_string(),
            semantic_role: SemanticRole::Generic,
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
                component: "ProgressBar".to_string(),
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

        let label = get_str_prop(props, "label").unwrap_or("Progress");
        let value = get_f32_prop(props, "value").unwrap_or(0.0).clamp(0.0, 100.0);
        let show_percent = get_bool_prop(props, "showPercent").unwrap_or(true);
        let tone = get_str_prop(props, "tone").unwrap_or("brand");
        let fill_color = match tone {
            "success" => "$color.status.success",
            "warning" => "$color.status.warning",
            "danger" => "$color.status.danger",
            _ => "$color.brand.primary",
        };

        let header_id = format!("{root_id}__header");
        let label_id = format!("{header_id}__label");
        nodes.insert(
            label_id.clone(),
            prim_text(label_id.clone(), "Label", label, "$type.body.md", "$color.text.primary"),
        );
        let mut header_children = vec![label_id];
        if show_percent {
            let pct_id = format!("{header_id}__pct");
            nodes.insert(
                pct_id.clone(),
                prim_text(
                    pct_id.clone(),
                    "Percent",
                    format!("{}%", value.round() as u32),
                    "$type.caption",
                    "$color.text.secondary",
                ),
            );
            header_children.push(pct_id);
        }
        nodes.insert(
            header_id.clone(),
            prim_container(
                header_id.clone(),
                "Progress Header",
                LayoutStyle {
                    mode: LayoutMode::Flex,
                    direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    width: SizingConstraint::Fill,
                    height: SizingConstraint::Hug,
                    ..Default::default()
                },
                SurfaceStyle::default(),
                header_children,
            ),
        );

        let track_id = format!("{root_id}__track");
        let fill_id = format!("{track_id}__fill");
        let fill_w = (value / 100.0 * 240.0).max(8.0);
        nodes.insert(
            fill_id.clone(),
            prim_container(
                fill_id.clone(),
                "Progress Fill",
                LayoutStyle {
                    mode: LayoutMode::Flex,
                    direction: FlexDirection::Row,
                    width: SizingConstraint::Fixed(fill_w),
                    height: SizingConstraint::Fixed(8.0),
                    ..Default::default()
                },
                SurfaceStyle {
                    background_token: Some(fill_color.to_string()),
                    radius_token: Some("$radius.full".to_string()),
                    ..Default::default()
                },
                vec![],
            ),
        );
        nodes.insert(
            track_id.clone(),
            prim_container(
                track_id.clone(),
                "Progress Track",
                LayoutStyle {
                    mode: LayoutMode::Flex,
                    direction: FlexDirection::Row,
                    width: SizingConstraint::Fill,
                    height: SizingConstraint::Fixed(8.0),
                    ..Default::default()
                },
                SurfaceStyle {
                    background_token: Some("$color.surface.subtle".to_string()),
                    radius_token: Some("$radius.full".to_string()),
                    ..Default::default()
                },
                vec![fill_id],
            ),
        );

        let mut root_layout = instance.layout.clone();
        root_layout.mode = LayoutMode::Flex;
        root_layout.direction = FlexDirection::Column;
        if root_layout.gap_token == "$space.0" {
            root_layout.gap_token = "$space.2".to_string();
        }
        if root_layout.padding.top == "$space.0" && root_layout.padding.left == "$space.0" {
            root_layout.padding = PaddingTokens {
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
                root_layout,
                instance.surface.clone(),
                vec![header_id, track_id],
            ),
        );

        ExpandedPrimitiveTree { root_id, nodes }
    }
}
