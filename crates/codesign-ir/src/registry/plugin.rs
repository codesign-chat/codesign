use crate::components::ComponentSpec;
use crate::schema::{
    DesignDocument, DesignNode, LayoutStyle, NodeKind, SemanticRole, SizingConstraint,
    SurfaceStyle,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ComponentPack {
    Core,
    Dashboard,
    Marketing,
    Mobile,
    Forms,
}

impl ComponentPack {
    pub fn as_str(&self) -> &'static str {
        match self {
            ComponentPack::Core => "core",
            ComponentPack::Dashboard => "dashboard",
            ComponentPack::Marketing => "marketing",
            ComponentPack::Mobile => "mobile",
            ComponentPack::Forms => "forms",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "core" => Some(ComponentPack::Core),
            "dashboard" => Some(ComponentPack::Dashboard),
            "marketing" => Some(ComponentPack::Marketing),
            "mobile" => Some(ComponentPack::Mobile),
            "forms" => Some(ComponentPack::Forms),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinterMeta {
    pub min_touch_target_px: Option<f32>,
    pub min_width_px: Option<f32>,
    pub requires_contrast_check: bool,
    pub is_landmark_region: bool,
}

impl Default for LinterMeta {
    fn default() -> Self {
        Self {
            min_touch_target_px: None,
            min_width_px: None,
            requires_contrast_check: true,
            is_landmark_region: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExpandedPrimitiveTree {
    pub root_id: String,
    pub nodes: BTreeMap<String, DesignNode>,
}

pub trait ComponentPlugin: Send + Sync {
    fn name(&self) -> &'static str;
    fn pack(&self) -> ComponentPack;
    fn tags(&self) -> &'static [&'static str];
    fn when_to_use(&self) -> &'static str;
    fn when_not_to_use(&self) -> Option<&'static str> {
        None
    }
    fn spec(&self) -> ComponentSpec;
    fn linter_meta(&self) -> LinterMeta {
        LinterMeta::default()
    }
    fn example_node(&self) -> DesignNode;
    fn expand_to_primitives(
        &self,
        instance: &DesignNode,
        doc: &DesignDocument,
    ) -> ExpandedPrimitiveTree;
    fn custom_react_export(
        &self,
        _instance: &DesignNode,
        _children_jsx: &[String],
        _indent: usize,
    ) -> Option<String> {
        None
    }
}

pub fn prim_container(
    id: String,
    name: impl Into<String>,
    layout: LayoutStyle,
    surface: SurfaceStyle,
    children: Vec<String>,
) -> DesignNode {
    DesignNode {
        id,
        name: name.into(),
        semantic_role: SemanticRole::Generic,
        locked_by_human: false,
        shared_id: None,
        layout,
        surface,
        interaction: None,
        kind: NodeKind::Container { children },
    }
}

pub fn prim_text(
    id: String,
    name: impl Into<String>,
    content: impl Into<String>,
    typography_token: impl Into<String>,
    color_token: impl Into<String>,
) -> DesignNode {
    DesignNode {
        id,
        name: name.into(),
        semantic_role: SemanticRole::Paragraph,
        locked_by_human: false,
        shared_id: None,
        layout: LayoutStyle {
            width: SizingConstraint::Hug,
            height: SizingConstraint::Hug,
            ..Default::default()
        },
        surface: SurfaceStyle::default(),
        interaction: None,
        kind: NodeKind::Text {
            content: content.into(),
            typography_token: typography_token.into(),
            color_token: color_token.into(),
            max_lines: Some(1),
            align: None,
        },
    }
}
