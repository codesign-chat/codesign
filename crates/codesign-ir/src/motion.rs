use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InteractionState {
    Default,
    Hover,
    Press,
    Focus,
    Active,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StateStyleOverride {
    #[serde(default)]
    pub background_token: Option<String>,
    #[serde(default)]
    pub border_token: Option<String>,
    #[serde(default)]
    pub text_color_token: Option<String>,
    #[serde(default)]
    pub shadow_token: Option<String>,
    #[serde(default)]
    pub scale: Option<f32>,
    #[serde(default)]
    pub translate_x: Option<f32>,
    #[serde(default)]
    pub translate_y: Option<f32>,
    #[serde(default)]
    pub rotate_deg: Option<f32>,
    #[serde(default)]
    pub opacity: Option<f32>,
}

impl Default for StateStyleOverride {
    fn default() -> Self {
        Self {
            background_token: None,
            border_token: None,
            text_color_token: None,
            shadow_token: None,
            scale: None,
            translate_x: None,
            translate_y: None,
            rotate_deg: None,
            opacity: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum InteractionAction {
    Navigate { target_screen_id: String },
    OpenModal { modal_node_id: String },
    CloseModal { modal_node_id: String },
    ToggleState { state: InteractionState },
    TriggerVectorMorph { target_node_id: String, state_name: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TransitionSpec {
    pub duration_token: String,
    pub easing_token: String,
}

impl Default for TransitionSpec {
    fn default() -> Self {
        Self {
            duration_token: "$duration.fast".to_string(),
            easing_token: "$easing.spring.snappy".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NodeInteraction {
    #[serde(default)]
    pub states: BTreeMap<InteractionState, StateStyleOverride>,
    #[serde(default)]
    pub on_click: Option<InteractionAction>,
    #[serde(default)]
    pub transition: TransitionSpec,
}

impl Default for NodeInteraction {
    fn default() -> Self {
        Self {
            states: BTreeMap::new(),
            on_click: None,
            transition: TransitionSpec::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChoreographyMode {
    Parallel,
    Sequence,
    Stagger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChoreographyPreset {
    FadeUp,
    FadeIn,
    ScaleIn,
    SlideLeft,
    SlideRight,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChoreographyItem {
    pub node_id: String,
    pub preset: ChoreographyPreset,
    #[serde(default = "default_duration_normal")]
    pub duration_token: String,
    #[serde(default = "default_easing_enter")]
    pub easing_token: String,
    #[serde(default)]
    pub delay_ms: u32,
    #[serde(default)]
    pub loop_infinite: bool,
    /// Optional explicit non-GPU properties (flagged by Motion Linter if provided).
    #[serde(default)]
    pub extra_properties: Vec<String>,
}

fn default_duration_normal() -> String {
    "$duration.normal".to_string()
}

fn default_easing_enter() -> String {
    "$easing.enter".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChoreographyTrack {
    pub id: String,
    pub screen_id: String,
    pub name: String,
    pub mode: ChoreographyMode,
    #[serde(default)]
    pub stagger_token: Option<String>,
    pub items: Vec<ChoreographyItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VectorPartKeyframe {
    /// Normalized time in `0.0 ..= 1.0`.
    pub at: f32,
    #[serde(default)]
    pub rotate_deg: Option<f32>,
    #[serde(default)]
    pub scale: Option<f32>,
    #[serde(default)]
    pub translate_x: Option<f32>,
    #[serde(default)]
    pub translate_y: Option<f32>,
    #[serde(default)]
    pub opacity: Option<f32>,
    #[serde(default)]
    pub trim_start: Option<f32>,
    #[serde(default)]
    pub trim_end: Option<f32>,
    #[serde(default)]
    pub morph_to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VectorPartTrack {
    pub part_id: String,
    pub keyframes: Vec<VectorPartKeyframe>,
    #[serde(default = "default_duration_normal")]
    pub duration_token: String,
    #[serde(default = "default_easing_standard")]
    pub easing_token: String,
    #[serde(default)]
    pub loop_infinite: bool,
}

fn default_easing_standard() -> String {
    "$easing.standard".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VectorRigAnimation {
    pub node_id: String,
    pub tracks: Vec<VectorPartTrack>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MotionDocument {
    #[serde(default)]
    pub choreography_tracks: Vec<ChoreographyTrack>,
    #[serde(default)]
    pub vector_animations: Vec<VectorRigAnimation>,
}
