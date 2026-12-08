use crate::components::{get_str_prop, ComponentCategory, ComponentSpec, PropKind, PropSpec};
use crate::registry::plugin::{
    prim_container, prim_text, ComponentPack, ComponentPlugin, ExpandedPrimitiveTree, LinterMeta,
};
use crate::schema::{
    AlignItems, DesignDocument, DesignNode, FlexDirection, LayoutMode, LayoutStyle, NodeKind,
    PaddingTokens, SemanticRole, SizingConstraint, SurfaceStyle,
};
use std::collections::BTreeMap;

pub struct StepperPlugin;

static PROPS: &[PropSpec] = &[
    PropSpec {
        name: "steps",
        kind: PropKind::StepArray,
        required: true,
        enum_values: &[],
        min_len: Some(2),
        max_len: Some(8),
        description: "Array of { title, description?, status: completed|current|upcoming }",
    },
    PropSpec {
        name: "direction",
        kind: PropKind::Enum,
        required: false,
        enum_values: &["horizontal", "vertical"],
        min_len: None,
        max_len: None,
        description: "Stepper layout axis",
    },
];

impl ComponentPlugin for StepperPlugin {
    fn name(&self) -> &'static str {
        "Stepper"
    }

    fn pack(&self) -> ComponentPack {
        ComponentPack::Dashboard
    }

    fn tags(&self) -> &'static [&'static str] {
        &["stepper", "steps", "wizard", "progress", "workflow", "步骤条", "流程", "向导"]
    }

    fn when_to_use(&self) -> &'static str {
        "Display sequential multi-step workflow progress with completed, current, and upcoming states."
    }

    fn when_not_to_use(&self) -> Option<&'static str> {
        Some("Do not use for switching peer views; use Tabs.")
    }

    fn spec(&self) -> ComponentSpec {
        ComponentSpec {
            name: "Stepper",
            category: ComponentCategory::Navigation,
            variants: &["default", "numbered"],
            default_variant: "default",
            props: PROPS,
            slots: &[],
            interactive: false,
            compact_signature: "Stepper(default|numbered; props: steps[{title,description?,status}], direction?=horizontal|vertical)",
            example_props_json: r#"{"steps":[{"title":"Account","description":"Create workspace","status":"completed"},{"title":"Billing","description":"Select plan","status":"current"},{"title":"Deploy","status":"upcoming"}],"direction":"horizontal"}"#,
        }
    }

    fn linter_meta(&self) -> LinterMeta {
        LinterMeta {
            min_touch_target_px: None,
            min_width_px: Some(220.0),
            requires_contrast_check: true,
            is_landmark_region: false,
        }
    }

    fn example_node(&self) -> DesignNode {
        let props: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(self.spec().example_props_json).unwrap_or_default();
        DesignNode {
            id: "ex_stepper".to_string(),
            name: "Example Stepper".to_string(),
            semantic_role: SemanticRole::Nav,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                mode: LayoutMode::Flex,
                direction: FlexDirection::Row,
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
                component: "Stepper".to_string(),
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

        let direction = get_str_prop(props, "direction").unwrap_or("horizontal");
        let is_vertical = direction == "vertical";
        let steps = props
            .get("steps")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut children = Vec::new();
        for (idx, step) in steps.iter().enumerate() {
            let title = step
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Step");
            let desc = step.get("description").and_then(|v| v.as_str());
            let status = step
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("upcoming");

            let step_id = format!("{root_id}__step_{idx}");
            let badge_id = format!("{step_id}__num");
            let badge_txt_id = format!("{badge_id}__txt");
            let num_label = if status == "completed" {
                "✓".to_string()
            } else {
                format!("{}", idx + 1)
            };
            let (badge_bg, badge_fg) = match status {
                "completed" | "current" => ("$color.brand.primary", "$color.text.onBrand"),
                _ => ("$color.surface.subtle", "$color.text.secondary"),
            };

            nodes.insert(
                badge_txt_id.clone(),
                prim_text(badge_txt_id.clone(), "Step Num", num_label, "$type.caption", badge_fg),
            );
            nodes.insert(
                badge_id.clone(),
                prim_container(
                    badge_id.clone(),
                    "Step Indicator",
                    LayoutStyle {
                    mode: LayoutMode::Flex,
                    direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    width: SizingConstraint::Fixed(24.0),
                    height: SizingConstraint::Fixed(24.0),
                    padding: PaddingTokens {
                        top: "$space.1".to_string(),
                        right: "$space.2".to_string(),
                        bottom: "$space.1".to_string(),
                        left: "$space.2".to_string(),
                    },
                    ..Default::default()
                },
                SurfaceStyle {
                    background_token: Some(badge_bg.to_string()),
                    radius_token: Some("$radius.full".to_string()),
                    ..Default::default()
                },
                vec![badge_txt_id],
            ),
        );

        let label_col_id = format!("{step_id}__labels");
        let title_id = format!("{label_col_id}__title");
        let title_color = if status == "upcoming" {
            "$color.text.muted"
        } else {
            "$color.text.primary"
        };
        nodes.insert(
            title_id.clone(),
            prim_text(title_id.clone(), "Step Title", title, "$type.body.md", title_color),
        );
        let mut col_children = vec![title_id];
        if let Some(d) = desc.filter(|s| !s.is_empty()) {
            let desc_id = format!("{label_col_id}__desc");
            nodes.insert(
                desc_id.clone(),
                prim_text(desc_id.clone(), "Step Desc", d, "$type.caption", "$color.text.secondary"),
            );
            col_children.push(desc_id);
        }
        nodes.insert(
            label_col_id.clone(),
            prim_container(
                label_col_id.clone(),
                "Step Labels",
                LayoutStyle {
                    mode: LayoutMode::Flex,
                    direction: FlexDirection::Column,
                    width: SizingConstraint::Hug,
                    height: SizingConstraint::Hug,
                    ..Default::default()
                },
                SurfaceStyle::default(),
                col_children,
            ),
        );

        nodes.insert(
            step_id.clone(),
            prim_container(
                step_id.clone(),
                format!("Step {}", idx + 1),
                LayoutStyle {
                    mode: LayoutMode::Flex,
                    direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    gap_token: "$space.2".to_string(),
                    width: SizingConstraint::Hug,
                    height: SizingConstraint::Hug,
                    ..Default::default()
                },
                SurfaceStyle::default(),
                vec![badge_id, label_col_id],
            ),
        );
        children.push(step_id);
        }

        let mut root_layout = instance.layout.clone();
        root_layout.mode = LayoutMode::Flex;
        root_layout.direction = if is_vertical {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        };
        root_layout.wrap = !is_vertical;
        if root_layout.gap_token == "$space.0" {
            root_layout.gap_token = "$space.4".to_string();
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
                children,
            ),
        );

        ExpandedPrimitiveTree { root_id, nodes }
    }
}
