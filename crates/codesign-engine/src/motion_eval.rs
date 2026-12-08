use codesign_geometry::interpolate_svg_paths;
use codesign_ir::{
    resolve_duration_token, resolve_easing_token, resolve_stagger_token, resolve_vector_rig,
    vector_morph_state_path, ChoreographyMode, ChoreographyPreset, DesignDocument, EasingKind,
    InteractionState, NodeKind, VectorPartKeyframe,
};
use codesign_layout::LayoutResult;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeFrameTransform {
    pub translate_x: f32,
    pub translate_y: f32,
    pub scale: f32,
    pub rotate_deg: f32,
    pub opacity: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub override_background_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub override_border_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub override_text_color_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub override_shadow_token: Option<String>,
}

impl Default for NodeFrameTransform {
    fn default() -> Self {
        Self {
            translate_x: 0.0,
            translate_y: 0.0,
            scale: 1.0,
            rotate_deg: 0.0,
            opacity: 1.0,
            override_background_token: None,
            override_border_token: None,
            override_text_color_token: None,
            override_shadow_token: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorPartFrame {
    pub part_id: String,
    pub pivot: [f32; 2],
    pub path_d: String,
    pub rotate_deg: f32,
    pub scale: f32,
    pub translate_x: f32,
    pub translate_y: f32,
    pub opacity: f32,
    pub trim_start: f32,
    pub trim_end: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluatedFrame {
    pub t: f32,
    pub active_state: InteractionState,
    pub reduced_motion: bool,
    pub node_transforms: BTreeMap<String, NodeFrameTransform>,
    pub vector_parts: BTreeMap<String, Vec<VectorPartFrame>>,
}

/// Evaluates cubic-bezier(x1, y1, x2, y2) at t in [0, 1].
pub fn eval_cubic_bezier(p: [f32; 4], t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) as f64;
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let (x1, y1, x2, y2) = (p[0] as f64, p[1] as f64, p[2] as f64, p[3] as f64);
    let sample_x = |s: f64| -> f64 {
        let u = 1.0 - s;
        3.0 * u * u * s * x1 + 3.0 * u * s * s * x2 + s * s * s
    };
    let sample_y = |s: f64| -> f64 {
        let u = 1.0 - s;
        3.0 * u * u * s * y1 + 3.0 * u * s * s * y2 + s * s * s
    };

    let mut lo = 0.0;
    let mut hi = 1.0;
    let mut s = t;
    for _ in 0..16 {
        s = (lo + hi) * 0.5;
        if sample_x(s) < t {
            lo = s;
        } else {
            hi = s;
        }
    }
    sample_y(s) as f32
}

/// Damped harmonic oscillator step response from 0 -> 1 over duration `duration_sec`.
pub fn eval_spring_oscillator(stiffness: f32, damping: f32, mass: f32, duration_sec: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let k = stiffness.max(10.0) as f64;
    let c = damping.max(1.0) as f64;
    let m = mass.max(0.1) as f64;
    let time = (t * duration_sec.max(0.15)) as f64;

    let omega0 = (k / m).sqrt();
    let zeta = c / (2.0 * (k * m).sqrt());
    let val = if zeta < 1.0 {
        let omegad = omega0 * (1.0 - zeta * zeta).sqrt();
        let envelope = (-zeta * omega0 * time).exp();
        1.0 - envelope * ((time * omegad).cos() + (zeta / (1.0 - zeta * zeta).sqrt()) * (time * omegad).sin())
    } else {
        let envelope = (-omega0 * time).exp();
        1.0 - envelope * (1.0 + omega0 * time)
    };
    // Smoothly settle exact endpoint near t=1.0
    let blend = if t > 0.9 { (t - 0.9) / 0.1 } else { 0.0 };
    (val as f32) * (1.0 - blend) + 1.0 * blend
}

pub fn eval_easing_token(token: &str, duration_ms: u32, t: f32) -> f32 {
    let Some(spec) = resolve_easing_token(token) else {
        return t.clamp(0.0, 1.0);
    };
    match spec.kind {
        EasingKind::CubicBezier => eval_cubic_bezier(spec.cubic, t),
        EasingKind::Spring => {
            eval_spring_oscillator(spec.stiffness, spec.damping, spec.mass, duration_ms as f32 / 1000.0, t)
        }
    }
}

/// Pure deterministic time evaluator `evaluateAt(IR, state, t)` across all 3 Motion layers.
pub fn evaluate_at(
    doc: &DesignDocument,
    _layout: &LayoutResult,
    active_state: InteractionState,
    norm_t: f32,
    reduced_motion: bool,
) -> EvaluatedFrame {
    let t = norm_t.clamp(0.0, 1.0);
    let mut node_transforms: BTreeMap<String, NodeFrameTransform> = BTreeMap::new();
    let mut vector_parts: BTreeMap<String, Vec<VectorPartFrame>> = BTreeMap::new();

    // Layer A: Interactive state overrides
    for (id, node) in &doc.nodes {
        let mut tf = NodeFrameTransform::default();
        if let Some(inter) = &node.interaction {
            if active_state != InteractionState::Default {
                if let Some(ov) = inter.states.get(&active_state) {
                    let dur_ms = resolve_duration_token(&inter.transition.duration_token).unwrap_or(180);
                    let eased = eval_easing_token(&inter.transition.easing_token, dur_ms, t);
                    tf.override_background_token = ov.background_token.clone();
                    tf.override_border_token = ov.border_token.clone();
                    tf.override_text_color_token = ov.text_color_token.clone();
                    tf.override_shadow_token = ov.shadow_token.clone();
                    if let Some(op) = ov.opacity {
                        tf.opacity = 1.0 + (op - 1.0) * eased;
                    }
                    if !reduced_motion {
                        if let Some(sc) = ov.scale {
                            tf.scale = 1.0 + (sc - 1.0) * eased;
                        }
                        if let Some(tx) = ov.translate_x {
                            tf.translate_x = tx * eased;
                        }
                        if let Some(ty) = ov.translate_y {
                            tf.translate_y = ty * eased;
                        }
                        if let Some(rot) = ov.rotate_deg {
                            tf.rotate_deg = rot * eased;
                        }
                    }
                }
            }
        }
        node_transforms.insert(id.clone(), tf);
    }

    // Layer B: Choreography Tracks
    for track in &doc.motion.choreography_tracks {
        let stagger_ms = track
            .stagger_token
            .as_deref()
            .and_then(resolve_stagger_token)
            .unwrap_or(0);
        let mut cursor_ms = 0u32;
        let mut windows = Vec::with_capacity(track.items.len());
        let mut total_ms = 0u32;

        for (idx, item) in track.items.iter().enumerate() {
            let dur = resolve_duration_token(&item.duration_token).unwrap_or(300).max(1);
            let start = match track.mode {
                ChoreographyMode::Parallel => item.delay_ms,
                ChoreographyMode::Sequence => cursor_ms + item.delay_ms,
                ChoreographyMode::Stagger => (idx as u32) * stagger_ms + item.delay_ms,
            };
            let end = start + dur;
            cursor_ms = end;
            total_ms = total_ms.max(end);
            windows.push((item, start, dur));
        }

        let total = total_ms.max(1) as f32;
        let abs_ms = t * total;

        for (item, start_ms, dur_ms) in windows {
            let local_t = if abs_ms <= start_ms as f32 {
                0.0
            } else if abs_ms >= (start_ms + dur_ms) as f32 {
                1.0
            } else {
                (abs_ms - start_ms as f32) / dur_ms as f32
            };
            let eased = eval_easing_token(&item.easing_token, dur_ms, local_t);
            let tf = node_transforms
                .entry(item.node_id.clone())
                .or_insert_with(NodeFrameTransform::default);

            if reduced_motion {
                tf.opacity *= eased.clamp(0.0, 1.0);
            } else {
                match item.preset {
                    ChoreographyPreset::FadeUp => {
                        tf.opacity *= eased.clamp(0.0, 1.0);
                        tf.translate_y += (1.0 - eased) * 16.0;
                    }
                    ChoreographyPreset::FadeIn => {
                        tf.opacity *= eased.clamp(0.0, 1.0);
                    }
                    ChoreographyPreset::ScaleIn => {
                        tf.opacity *= eased.clamp(0.0, 1.0);
                        tf.scale *= 0.92 + 0.08 * eased;
                    }
                    ChoreographyPreset::SlideLeft => {
                        tf.opacity *= eased.clamp(0.0, 1.0);
                        tf.translate_x += (1.0 - eased) * 24.0;
                    }
                    ChoreographyPreset::SlideRight => {
                        tf.opacity *= eased.clamp(0.0, 1.0);
                        tf.translate_x -= (1.0 - eased) * 24.0;
                    }
                }
            }
        }
    }

    // Layer C: Vector Rig Part Animations
    for (id, node) in &doc.nodes {
        let NodeKind::Vector { asset_key, .. } = &node.kind else {
            continue;
        };
        let Some(rig) = resolve_vector_rig(asset_key) else {
            continue;
        };
        let vanim = doc
            .motion
            .vector_animations
            .iter()
            .find(|v| v.node_id == *id);

        let mut parts_out = Vec::with_capacity(rig.parts.len());
        for part in rig.parts {
            let mut part_frame = VectorPartFrame {
                part_id: part.part_id.to_string(),
                pivot: part.pivot,
                path_d: part.path_d.to_string(),
                rotate_deg: 0.0,
                scale: 1.0,
                translate_x: 0.0,
                translate_y: 0.0,
                opacity: 1.0,
                trim_start: 0.0,
                trim_end: 1.0,
            };

            if let Some(va) = vanim {
                if let Some(track) = va.tracks.iter().find(|tr| tr.part_id == part.part_id) {
                    if !track.keyframes.is_empty() {
                        let dur_ms = resolve_duration_token(&track.duration_token).unwrap_or(300);
                        let eased_t = eval_easing_token(&track.easing_token, dur_ms, t);
                        apply_part_keyframes(
                            asset_key,
                            part.part_id,
                            part.path_d,
                            &track.keyframes,
                            eased_t,
                            reduced_motion,
                            &mut part_frame,
                        );
                    }
                }
            }
            parts_out.push(part_frame);
        }
        vector_parts.insert(id.clone(), parts_out);
    }

    EvaluatedFrame {
        t,
        active_state,
        reduced_motion,
        node_transforms,
        vector_parts,
    }
}

fn apply_part_keyframes(
    rig_key: &str,
    part_id: &str,
    default_d: &str,
    keyframes: &[VectorPartKeyframe],
    t: f32,
    reduced_motion: bool,
    out: &mut VectorPartFrame,
) {
    let mut sorted: Vec<&VectorPartKeyframe> = keyframes.iter().collect();
    sorted.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap_or(std::cmp::Ordering::Equal));

    let (kf_a, kf_b, local_t) = if t <= sorted[0].at {
        (sorted[0], sorted[0], 0.0)
    } else if t >= sorted[sorted.len() - 1].at {
        let last = sorted[sorted.len() - 1];
        (last, last, 1.0)
    } else {
        let mut pair = (sorted[0], sorted[0], 0.0);
        for w in sorted.windows(2) {
            if t >= w[0].at && t <= w[1].at {
                let span = (w[1].at - w[0].at).max(1e-5);
                pair = (w[0], w[1], ((t - w[0].at) / span).clamp(0.0, 1.0));
                break;
            }
        }
        pair
    };

    let lerp = |a: Option<f32>, b: Option<f32>, def: f32| -> f32 {
        let va = a.unwrap_or(def);
        let vb = b.unwrap_or(va);
        va + (vb - va) * local_t
    };

    out.opacity = lerp(kf_a.opacity, kf_b.opacity, 1.0).clamp(0.0, 1.0);
    out.trim_start = lerp(kf_a.trim_start, kf_b.trim_start, 0.0).clamp(0.0, 1.0);
    out.trim_end = lerp(kf_a.trim_end, kf_b.trim_end, 1.0).clamp(0.0, 1.0);

    if !reduced_motion {
        out.rotate_deg = lerp(kf_a.rotate_deg, kf_b.rotate_deg, 0.0);
        out.scale = lerp(kf_a.scale, kf_b.scale, 1.0);
        out.translate_x = lerp(kf_a.translate_x, kf_b.translate_x, 0.0);
        out.translate_y = lerp(kf_a.translate_y, kf_b.translate_y, 0.0);
    }

    let path_a = kf_a
        .morph_to
        .as_deref()
        .and_then(|st| vector_morph_state_path(rig_key, st, part_id))
        .unwrap_or(default_d);
    let path_b = kf_b
        .morph_to
        .as_deref()
        .and_then(|st| vector_morph_state_path(rig_key, st, part_id))
        .unwrap_or(path_a);

    if path_a != path_b && !reduced_motion {
        if let Some(interpolated) = interpolate_svg_paths(path_a, path_b, local_t) {
            out.path_d = interpolated;
        } else {
            out.path_d = path_b.to_string();
        }
    } else {
        out.path_d = path_b.to_string();
    }
}
