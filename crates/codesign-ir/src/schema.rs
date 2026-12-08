use crate::motion::{MotionDocument, NodeInteraction};
use crate::tokens::{resolve_color_with_overrides, RgbaColor, ThemeMode};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ViewportPreset {
    Mobile,
    Tablet,
    Desktop,
}

impl ViewportPreset {
    pub fn default_width(self) -> f32 {
        match self {
            ViewportPreset::Mobile => 390.0,
            ViewportPreset::Tablet => 768.0,
            ViewportPreset::Desktop => 1440.0,
        }
    }

    pub fn is_mobile(self) -> bool {
        matches!(self, ViewportPreset::Mobile)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SemanticRole {
    Screen,
    Header,
    Nav,
    Main,
    Aside,
    Section,
    Footer,
    Card,
    Form,
    List,
    Toolbar,
    H1,
    H2,
    H3,
    Paragraph,
    Caption,
    Badge,
    ButtonGroup,
    Dialog,
    Generic,
}

impl Default for SemanticRole {
    fn default() -> Self {
        Self::Generic
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LayoutMode {
    Flex,
    Grid,
}

impl Default for LayoutMode {
    fn default() -> Self {
        Self::Flex
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FlexDirection {
    Row,
    Column,
}

impl Default for FlexDirection {
    fn default() -> Self {
        Self::Column
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AlignItems {
    Start,
    Center,
    End,
    Stretch,
}

impl Default for AlignItems {
    fn default() -> Self {
        Self::Stretch
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JustifyContent {
    Start,
    Center,
    End,
    SpaceBetween,
}

impl Default for JustifyContent {
    fn default() -> Self {
        Self::Start
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", content = "value", rename_all = "camelCase", deny_unknown_fields)]
pub enum SizingConstraint {
    Hug,
    Fill,
    Fixed(f32),
}

impl Default for SizingConstraint {
    fn default() -> Self {
        Self::Hug
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OverflowBehavior {
    Visible,
    Clip,
    Scroll,
}

impl Default for OverflowBehavior {
    fn default() -> Self {
        Self::Visible
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OverlayAnchor {
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
    Center,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OverlayPosition {
    pub anchor: OverlayAnchor,
    #[serde(default = "default_space_2")]
    pub offset_x_token: String,
    #[serde(default = "default_space_2")]
    pub offset_y_token: String,
}

fn default_space_0() -> String {
    "$space.0".to_string()
}

fn default_space_2() -> String {
    "$space.2".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PaddingTokens {
    #[serde(default = "default_space_0")]
    pub top: String,
    #[serde(default = "default_space_0")]
    pub right: String,
    #[serde(default = "default_space_0")]
    pub bottom: String,
    #[serde(default = "default_space_0")]
    pub left: String,
}

impl Default for PaddingTokens {
    fn default() -> Self {
        Self {
            top: "$space.0".to_string(),
            right: "$space.0".to_string(),
            bottom: "$space.0".to_string(),
            left: "$space.0".to_string(),
        }
    }
}

impl PaddingTokens {
    pub fn uniform(token: &str) -> Self {
        Self {
            top: token.to_string(),
            right: token.to_string(),
            bottom: token.to_string(),
            left: token.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LayoutStyle {
    #[serde(default)]
    pub mode: LayoutMode,
    #[serde(default)]
    pub direction: FlexDirection,
    #[serde(default)]
    pub wrap: bool,
    #[serde(default = "default_space_0")]
    pub gap_token: String,
    #[serde(default)]
    pub padding: PaddingTokens,
    #[serde(default)]
    pub width: SizingConstraint,
    #[serde(default)]
    pub height: SizingConstraint,
    #[serde(default)]
    pub min_width: Option<f32>,
    #[serde(default)]
    pub max_width: Option<f32>,
    #[serde(default)]
    pub min_height: Option<f32>,
    #[serde(default)]
    pub max_height: Option<f32>,
    #[serde(default)]
    pub align_items: AlignItems,
    #[serde(default)]
    pub justify_content: JustifyContent,
    #[serde(default)]
    pub grid_columns: Option<u8>,
    #[serde(default)]
    pub overflow: OverflowBehavior,
    #[serde(default)]
    pub overlay: Option<OverlayPosition>,
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            mode: LayoutMode::Flex,
            direction: FlexDirection::Column,
            wrap: false,
            gap_token: "$space.0".to_string(),
            padding: PaddingTokens::default(),
            width: SizingConstraint::Hug,
            height: SizingConstraint::Hug,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            align_items: AlignItems::Stretch,
            justify_content: JustifyContent::Start,
            grid_columns: None,
            overflow: OverflowBehavior::Visible,
            overlay: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfaceStyle {
    #[serde(default)]
    pub background_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_image: Option<String>,
    #[serde(default)]
    pub border_token: Option<String>,
    #[serde(default)]
    pub border_width: Option<f32>,
    #[serde(default)]
    pub radius_token: Option<String>,
    #[serde(default)]
    pub shadow_token: Option<String>,
    #[serde(default)]
    pub blur_token: Option<String>,
    #[serde(default)]
    pub opacity: Option<f32>,
}

impl Default for SurfaceStyle {
    fn default() -> Self {
        Self {
            background_token: None,
            background_image: None,
            border_token: None,
            border_width: None,
            radius_token: None,
            shadow_token: None,
            blur_token: None,
            opacity: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BooleanOp {
    Union,
    Subtract,
    Intersect,
    Exclude,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum PrimitiveShape {
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        #[serde(default)]
        rx: f32,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
    },
    Ellipse {
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
    },
    Polygon {
        cx: f32,
        cy: f32,
        radius: f32,
        sides: u8,
    },
    Star {
        cx: f32,
        cy: f32,
        outer_radius: f32,
        inner_radius: f32,
        points: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaAspectRatio {
    #[serde(rename = "1:1")]
    Ratio1x1,
    #[serde(rename = "16:9")]
    Ratio16x9,
    #[serde(rename = "4:3")]
    Ratio4x3,
    #[serde(rename = "3:2")]
    Ratio3x2,
}

impl MediaAspectRatio {
    pub fn ratio(self) -> f32 {
        match self {
            MediaAspectRatio::Ratio1x1 => 1.0,
            MediaAspectRatio::Ratio16x9 => 16.0 / 9.0,
            MediaAspectRatio::Ratio4x3 => 4.0 / 3.0,
            MediaAspectRatio::Ratio3x2 => 3.0 / 2.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaKind {
    Image,
    Avatar,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum NodeKind {
    Screen {
        viewport: ViewportPreset,
        width: f32,
        #[serde(default)]
        min_height: f32,
        #[serde(default)]
        responsive_group: Option<String>,
        #[serde(default)]
        children: Vec<String>,
    },
    Container {
        #[serde(default)]
        children: Vec<String>,
    },
    ComponentInstance {
        component: String,
        variant: String,
        #[serde(default)]
        props: BTreeMap<String, serde_json::Value>,
        #[serde(default)]
        slots: BTreeMap<String, Vec<String>>,
    },
    Text {
        content: String,
        typography_token: String,
        color_token: String,
        #[serde(default)]
        max_lines: Option<u32>,
        #[serde(default)]
        align: Option<String>,
    },
    Media {
        media_kind: MediaKind,
        aspect_ratio: MediaAspectRatio,
        #[serde(default)]
        alt: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        src: Option<String>,
        #[serde(default)]
        initials: Option<String>,
        #[serde(default)]
        accent_token: Option<String>,
        #[serde(default)]
        radius_token: Option<String>,
    },
    Vector {
        /// Either `$icon.*` or `$vector.*`.
        asset_key: String,
        #[serde(default = "default_icon_size")]
        size: f32,
        #[serde(default)]
        color_token: Option<String>,
    },
    BooleanGroup {
        op: BooleanOp,
        shapes: Vec<PrimitiveShape>,
        fill_token: String,
        #[serde(default)]
        stroke_token: Option<String>,
        #[serde(default)]
        width: f32,
        #[serde(default)]
        height: f32,
    },
}

fn default_icon_size() -> f32 {
    24.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesignNode {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub semantic_role: SemanticRole,
    #[serde(default)]
    pub locked_by_human: bool,
    #[serde(default)]
    pub shared_id: Option<String>,
    #[serde(default)]
    pub layout: LayoutStyle,
    #[serde(default)]
    pub surface: SurfaceStyle,
    #[serde(default)]
    pub interaction: Option<NodeInteraction>,
    pub kind: NodeKind,
}

impl DesignNode {
    pub fn child_ids(&self) -> Vec<&str> {
        match &self.kind {
            NodeKind::Screen { children, .. } | NodeKind::Container { children } => {
                children.iter().map(|s| s.as_str()).collect()
            }
            NodeKind::ComponentInstance { slots, .. } => slots
                .values()
                .flat_map(|v| v.iter().map(|s| s.as_str()))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn is_text_like(&self) -> bool {
        matches!(self.kind, NodeKind::Text { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DesignDocument {
    pub id: String,
    pub name: String,
    pub version: String,
    pub revision: u64,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub token_overrides: BTreeMap<String, String>,
    pub root_screen_ids: Vec<String>,
    pub nodes: BTreeMap<String, DesignNode>,
    #[serde(default)]
    pub motion: MotionDocument,
}

impl DesignDocument {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            version: "1.0.0".to_string(),
            revision: 1,
            theme: ThemeMode::Light,
            token_overrides: BTreeMap::new(),
            root_screen_ids: Vec::new(),
            nodes: BTreeMap::new(),
            motion: MotionDocument::default(),
        }
    }

    pub fn resolve_color(&self, key: &str) -> Option<RgbaColor> {
        resolve_color_with_overrides(key, self.theme, &self.token_overrides)
    }

    pub fn find_parent(&self, target_id: &str) -> Option<(String, Option<String>)> {
        for (id, node) in &self.nodes {
            match &node.kind {
                NodeKind::Screen { children, .. } | NodeKind::Container { children } => {
                    if children.iter().any(|c| c == target_id) {
                        return Some((id.clone(), None));
                    }
                }
                NodeKind::ComponentInstance { slots, .. } => {
                    for (slot_name, slot_children) in slots {
                        if slot_children.iter().any(|c| c == target_id) {
                            return Some((id.clone(), Some(slot_name.clone())));
                        }
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// Returns any locked node in the ancestor chain (including `node_id` itself).
    pub fn locked_ancestor_of(&self, node_id: &str) -> Option<String> {
        let mut cursor = Some(node_id.to_string());
        let mut guard = 0;
        while let Some(curr) = cursor {
            if guard > 128 {
                break;
            }
            guard += 1;
            if let Some(node) = self.nodes.get(&curr) {
                if node.locked_by_human {
                    return Some(curr);
                }
            }
            cursor = self.find_parent(&curr).map(|(p, _)| p);
        }
        None
    }

    /// Collects all descendant node IDs of `node_id` (excluding `node_id` itself).
    pub fn collect_descendants(&self, node_id: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![node_id.to_string()];
        let mut visited = std::collections::HashSet::new();
        while let Some(curr) = stack.pop() {
            if !visited.insert(curr.clone()) {
                continue;
            }
            if let Some(node) = self.nodes.get(&curr) {
                for cid in node.child_ids() {
                    out.push(cid.to_string());
                    stack.push(cid.to_string());
                }
            }
        }
        out
    }

    /// Returns the screen ID that contains `node_id` (or `node_id` itself if it's a Screen).
    pub fn screen_of(&self, node_id: &str) -> Option<String> {
        let mut cursor = Some(node_id.to_string());
        let mut guard = 0;
        while let Some(curr) = cursor {
            if guard > 128 {
                break;
            }
            guard += 1;
            if let Some(node) = self.nodes.get(&curr) {
                if matches!(node.kind, NodeKind::Screen { .. }) {
                    return Some(curr);
                }
            }
            cursor = self.find_parent(&curr).map(|(p, _)| p);
        }
        None
    }
}
