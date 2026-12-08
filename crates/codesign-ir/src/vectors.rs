use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorPartSpec {
    pub part_id: &'static str,
    /// Normalized pivot in 0..=1 coordinate space relative to 24x24 viewBox.
    pub pivot: [f32; 2],
    pub path_d: &'static str,
    pub stroke_width: f32,
    pub filled: bool,
    pub supports_trim: bool,
    pub default_color_token: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorMorphState {
    pub state_name: &'static str,
    /// Ordered per-part `d` paths matching `parts` 1-to-1 with identical SVG command skeleton & vertices.
    pub part_paths: &'static [(&'static str, &'static str)],
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorRigSpec {
    pub key: &'static str,
    pub view_box_size: f32,
    pub parts: &'static [VectorPartSpec],
    pub morph_states: &'static [VectorMorphState],
}

/// 5 built-in 24x24 Structured Vector Asset Rigs (`$vector.*`).
/// Note: `$vector.menu-close` morph states have identical M..L.. command skeletons for zero-tear linear interpolation.
pub const VECTOR_RIGS: &[VectorRigSpec] = &[
    VectorRigSpec {
        key: "$vector.check-circle",
        view_box_size: 24.0,
        parts: &[
            VectorPartSpec {
                part_id: "circle_ring",
                pivot: [0.5, 0.5],
                path_d: "M 12 2 C 17.523 2 22 6.477 22 12 C 22 17.523 17.523 22 12 22 C 6.477 22 2 17.523 2 12 C 2 6.477 6.477 2 12 2",
                stroke_width: 2.0,
                filled: false,
                supports_trim: true,
                default_color_token: "$color.status.success",
            },
            VectorPartSpec {
                part_id: "check_stroke",
                pivot: [0.5, 0.5],
                path_d: "M 7.5 12.5 L 10.5 15.5 L 16.5 9.0",
                stroke_width: 2.2,
                filled: false,
                supports_trim: true,
                default_color_token: "$color.status.success",
            },
        ],
        morph_states: &[],
    },
    VectorRigSpec {
        key: "$vector.bell",
        view_box_size: 24.0,
        parts: &[
            VectorPartSpec {
                part_id: "bell_body",
                pivot: [0.5, 0.12],
                path_d: "M 18 8 C 18 4.686 15.314 2 12 2 C 8.686 2 6 4.686 6 8 C 6 15 3 17 3 17 L 21 17 C 21 17 18 15 18 8",
                stroke_width: 2.0,
                filled: false,
                supports_trim: true,
                default_color_token: "$color.text.primary",
            },
            VectorPartSpec {
                part_id: "bell_clapper",
                pivot: [0.5, 0.12],
                path_d: "M 10.27 20.5 C 10.62 21.38 11.27 22 12 22 C 12.73 22 13.38 21.38 13.73 20.5",
                stroke_width: 2.0,
                filled: false,
                supports_trim: false,
                default_color_token: "$color.text.primary",
            },
            VectorPartSpec {
                part_id: "badge_dot",
                pivot: [0.75, 0.25],
                path_d: "M 18 4 C 19.38 4 20.5 5.12 20.5 6.5 C 20.5 7.88 19.38 9 18 9 C 16.62 9 15.5 7.88 15.5 6.5 C 15.5 5.12 16.62 4 18 4",
                stroke_width: 0.0,
                filled: true,
                supports_trim: false,
                default_color_token: "$color.status.danger",
            },
        ],
        morph_states: &[],
    },
    VectorRigSpec {
        key: "$vector.spinner",
        view_box_size: 24.0,
        parts: &[
            VectorPartSpec {
                part_id: "track_ring",
                pivot: [0.5, 0.5],
                path_d: "M 12 3 C 16.97 3 21 7.03 21 12 C 21 16.97 16.97 21 12 21 C 7.03 21 3 16.97 3 12 C 3 7.03 7.03 3 12 3",
                stroke_width: 2.2,
                filled: false,
                supports_trim: false,
                default_color_token: "$color.border.default",
            },
            VectorPartSpec {
                part_id: "arc_head",
                pivot: [0.5, 0.5],
                path_d: "M 12 3 C 16.97 3 21 7.03 21 12 C 21 16.97 16.97 21 12 21 C 7.03 21 3 16.97 3 12 C 3 7.03 7.03 3 12 3",
                stroke_width: 2.2,
                filled: false,
                supports_trim: true,
                default_color_token: "$color.brand.primary",
            },
        ],
        morph_states: &[],
    },
    VectorRigSpec {
        key: "$vector.menu-close",
        view_box_size: 24.0,
        parts: &[
            VectorPartSpec {
                part_id: "bar_top",
                pivot: [0.5, 0.5],
                path_d: "M 4 6 L 12 6 L 20 6",
                stroke_width: 2.2,
                filled: false,
                supports_trim: true,
                default_color_token: "$color.text.primary",
            },
            VectorPartSpec {
                part_id: "bar_mid",
                pivot: [0.5, 0.5],
                path_d: "M 4 12 L 12 12 L 20 12",
                stroke_width: 2.2,
                filled: false,
                supports_trim: true,
                default_color_token: "$color.text.primary",
            },
            VectorPartSpec {
                part_id: "bar_bottom",
                pivot: [0.5, 0.5],
                path_d: "M 4 18 L 12 18 L 20 18",
                stroke_width: 2.2,
                filled: false,
                supports_trim: true,
                default_color_token: "$color.text.primary",
            },
        ],
        morph_states: &[
            VectorMorphState {
                state_name: "menu",
                part_paths: &[
                    ("bar_top", "M 4 6 L 12 6 L 20 6"),
                    ("bar_mid", "M 4 12 L 12 12 L 20 12"),
                    ("bar_bottom", "M 4 18 L 12 18 L 20 18"),
                ],
            },
            VectorMorphState {
                state_name: "close",
                part_paths: &[
                    ("bar_top", "M 5 5 L 12 12 L 19 19"),
                    ("bar_mid", "M 12 12 L 12 12 L 12 12"),
                    ("bar_bottom", "M 5 19 L 12 12 L 19 5"),
                ],
            },
        ],
    },
    VectorRigSpec {
        key: "$vector.heart-like",
        view_box_size: 24.0,
        parts: &[
            VectorPartSpec {
                part_id: "heart_shape",
                pivot: [0.5, 0.52],
                path_d: "M 12 20 C 12 20 4 14.5 4 9.2 C 4 6.4 6.2 4.5 8.6 4.5 C 10.2 4.5 11.4 5.4 12 6.5 C 12.6 5.4 13.8 4.5 15.4 4.5 C 17.8 4.5 20 6.4 20 9.2 C 20 14.5 12 20 12 20",
                stroke_width: 1.8,
                filled: true,
                supports_trim: false,
                default_color_token: "$color.status.danger",
            },
            VectorPartSpec {
                part_id: "spark_ring",
                pivot: [0.5, 0.5],
                path_d: "M 12 1.5 L 12 3.2 M 20.5 6 L 19 7 M 20.5 17 L 19 16 M 3.5 6 L 5 7 M 3.5 17 L 5 16",
                stroke_width: 1.8,
                filled: false,
                supports_trim: true,
                default_color_token: "$color.status.warning",
            },
        ],
        morph_states: &[],
    },
];

pub fn resolve_vector_rig(key: &str) -> Option<&'static VectorRigSpec> {
    VECTOR_RIGS.iter().find(|r| r.key == key)
}

pub fn all_vector_rig_keys() -> Vec<&'static str> {
    VECTOR_RIGS.iter().map(|r| r.key).collect()
}

pub fn vector_part_exists(rig_key: &str, part_id: &str) -> bool {
    resolve_vector_rig(rig_key)
        .map(|rig| rig.parts.iter().any(|p| p.part_id == part_id))
        .unwrap_or(false)
}

pub fn vector_morph_state_path(rig_key: &str, state_name: &str, part_id: &str) -> Option<&'static str> {
    let rig = resolve_vector_rig(rig_key)?;
    let state = rig.morph_states.iter().find(|s| s.state_name == state_name)?;
    state
        .part_paths
        .iter()
        .find(|(p, _)| *p == part_id)
        .map(|(_, d)| *d)
}
