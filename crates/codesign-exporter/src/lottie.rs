use crate::react_tailwind::ExportedFile;
use codesign_engine::eval_easing_token;
use codesign_geometry::parse_svg_path_to_kurbo;
use codesign_ir::{
    resolve_color_token, resolve_duration_token, resolve_vector_rig, DesignDocument, NodeKind,
};
use codesign_layout::LayoutResult;
use kurbo::{PathEl, Point};
use serde_json::{json, Value};

/// Converts a `kurbo::BezPath` (whose SVG `A` arcs were already converted to cubic Beziers)
/// into Lottie shape `ks.k` vertices + in/out tangents (`i`, `o`, `v`, `c`).
fn bezpath_to_lottie_shape(d: &str) -> Value {
    let bez = parse_svg_path_to_kurbo(d);
    let mut vertices: Vec<[f64; 2]> = Vec::new();
    let mut in_t: Vec<[f64; 2]> = Vec::new();
    let mut out_t: Vec<[f64; 2]> = Vec::new();
    let mut closed = false;
    let mut cur = Point::ZERO;

    for el in bez.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                vertices.push([p.x, p.y]);
                in_t.push([0.0, 0.0]);
                out_t.push([0.0, 0.0]);
                cur = p;
            }
            PathEl::LineTo(p) => {
                vertices.push([p.x, p.y]);
                in_t.push([0.0, 0.0]);
                out_t.push([0.0, 0.0]);
                cur = p;
            }
            PathEl::QuadTo(p1, p2) => {
                // Elevate quadratic to cubic
                let c1 = Point::new(
                    cur.x + (2.0 / 3.0) * (p1.x - cur.x),
                    cur.y + (2.0 / 3.0) * (p1.y - cur.y),
                );
                let c2 = Point::new(
                    p2.x + (2.0 / 3.0) * (p1.x - p2.x),
                    p2.y + (2.0 / 3.0) * (p1.y - p2.y),
                );
                if let Some(last_out) = out_t.last_mut() {
                    *last_out = [c1.x - cur.x, c1.y - cur.y];
                }
                vertices.push([p2.x, p2.y]);
                in_t.push([c2.x - p2.x, c2.y - p2.y]);
                out_t.push([0.0, 0.0]);
                cur = p2;
            }
            PathEl::CurveTo(c1, c2, p) => {
                if let Some(last_out) = out_t.last_mut() {
                    *last_out = [c1.x - cur.x, c1.y - cur.y];
                }
                vertices.push([p.x, p.y]);
                in_t.push([c2.x - p.x, c2.y - p.y]);
                out_t.push([0.0, 0.0]);
                cur = p;
            }
            PathEl::ClosePath => {
                closed = true;
            }
        }
    }

    json!({
        "c": closed,
        "v": vertices,
        "i": in_t,
        "o": out_t
    })
}

/// Compiles animated Vector Rigs and baked BooleanGroups into valid Lottie JSON 5.7+ (`v: "5.7.14"`):
/// - `pivot` written into BOTH `ks.a` and `ks.p` for zero-offset rotation
/// - `trimStart/trimEnd` mapped to `ty: "tm"` (Trim Paths)
/// - Spring/cubic physics sampled into smooth baked keyframes
/// - `BooleanGroupNode` emitted as a flat `ty: "sh"` shape layer
pub fn compile_lottie_json(doc: &DesignDocument, layout: &LayoutResult) -> Vec<ExportedFile> {
    let fps = 60.0f32;
    let total_frames = 60.0f32;
    let mut files = Vec::new();

    for (node_id, node) in &doc.nodes {
        match &node.kind {
            NodeKind::Vector {
                asset_key,
                size,
                color_token,
            } => {
                let Some(rig) = resolve_vector_rig(asset_key) else {
                    continue;
                };
                let vanim = doc
                    .motion
                    .vector_animations
                    .iter()
                    .find(|v| v.node_id == *node_id);

                let scale_factor = (*size / 24.0).max(1.0);
                let comp_sz = (24.0 * scale_factor).round();
                let mut layers = Vec::new();

                for (idx, part) in rig.parts.iter().enumerate() {
                    let px = (part.pivot[0] * 24.0) as f64;
                    let py = (part.pivot[1] * 24.0) as f64;
                    let col = resolve_color_token(
                        color_token.as_deref().unwrap_or(part.default_color_token),
                        doc.theme,
                    )
                    .map(|c| c.to_normalized_rgb())
                    .unwrap_or([0.11, 0.30, 0.85, 1.0]);

                    let part_track = vanim
                        .and_then(|va| va.tracks.iter().find(|t| t.part_id == part.part_id));

                    let (rot_ks, op_ks, sc_ks, trim_item) = if let Some(tr) = part_track {
                        let dur_ms = resolve_duration_token(&tr.duration_token).unwrap_or(300);
                        let samples = 10usize;
                        let mut rot_kfs = Vec::new();
                        let mut op_kfs = Vec::new();
                        let mut sc_kfs = Vec::new();
                        let mut trim_s_kfs = Vec::new();
                        let mut trim_e_kfs = Vec::new();
                        let mut has_trim = false;

                        for s_i in 0..=samples {
                            let raw_t = s_i as f32 / samples as f32;
                            let eased_t = eval_easing_token(&tr.easing_token, dur_ms, raw_t);
                            let frame_t = raw_t * total_frames;

                            let (rot, op, sc, ts, te) = sample_keyframes(&tr.keyframes, eased_t);
                            if ts > 0.001 || te < 0.999 {
                                has_trim = true;
                            }
                            rot_kfs.push(json!({ "t": frame_t, "s": [rot] }));
                            op_kfs.push(json!({ "t": frame_t, "s": [op * 100.0] }));
                            sc_kfs.push(json!({ "t": frame_t, "s": [sc * 100.0, sc * 100.0, 100.0] }));
                            trim_s_kfs.push(json!({ "t": frame_t, "s": [ts * 100.0] }));
                            trim_e_kfs.push(json!({ "t": frame_t, "s": [te * 100.0] }));
                        }

                        let trim = if has_trim && part.supports_trim {
                            Some(json!({
                                "ty": "tm",
                                "nm": "Trim Paths",
                                "s": { "a": 1, "k": trim_s_kfs },
                                "e": { "a": 1, "k": trim_e_kfs },
                                "o": { "a": 0, "k": 0 }
                            }))
                        } else {
                            None
                        };

                        (
                            json!({ "a": 1, "k": rot_kfs }),
                            json!({ "a": 1, "k": op_kfs }),
                            json!({ "a": 1, "k": sc_kfs }),
                            trim,
                        )
                    } else {
                        (
                            json!({ "a": 0, "k": 0 }),
                            json!({ "a": 0, "k": 100 }),
                            json!({ "a": 0, "k": [100, 100, 100] }),
                            None,
                        )
                    };

                    let mut items = vec![
                        json!({
                            "ty": "sh",
                            "nm": part.part_id,
                            "ks": { "a": 0, "k": bezpath_to_lottie_shape(part.path_d) }
                        }),
                    ];
                    if let Some(tm) = trim_item {
                        items.push(tm);
                    }
                    if part.filled {
                        items.push(json!({
                            "ty": "fl",
                            "nm": "Fill",
                            "c": { "a": 0, "k": col },
                            "o": { "a": 0, "k": 100 }
                        }));
                    }
                    if !part.filled || part.stroke_width > 0.1 {
                        items.push(json!({
                            "ty": "st",
                            "nm": "Stroke",
                            "c": { "a": 0, "k": col },
                            "o": { "a": 0, "k": 100 },
                            "w": { "a": 0, "k": part.stroke_width },
                            "lc": 2,
                            "lj": 2
                        }));
                    }
                    items.push(json!({
                        "ty": "tr",
                        "p": { "a": 0, "k": [0, 0] },
                        "a": { "a": 0, "k": [0, 0] },
                        "s": { "a": 0, "k": [100, 100] },
                        "r": { "a": 0, "k": 0 },
                        "o": { "a": 0, "k": 100 }
                    }));

                    layers.push(json!({
                        "ddd": 0,
                        "ind": idx + 1,
                        "ty": 4,
                        "nm": part.part_id,
                        "sr": 1,
                        "ks": {
                            "o": op_ks,
                            "r": rot_ks,
                            "p": { "a": 0, "k": [px * scale_factor as f64, py * scale_factor as f64, 0] },
                            "a": { "a": 0, "k": [px, py, 0] },
                            "s": sc_ks
                        },
                        "shapes": [{
                            "ty": "gr",
                            "nm": part.part_id,
                            "it": items
                        }],
                        "ip": 0,
                        "op": total_frames,
                        "st": 0
                    }));
                }

                let lottie = json!({
                    "v": "5.7.14",
                    "fr": fps,
                    "ip": 0,
                    "op": total_frames,
                    "w": comp_sz,
                    "h": comp_sz,
                    "nm": node.id,
                    "ddd": 0,
                    "assets": [],
                    "layers": layers
                });
                files.push(ExportedFile {
                    path: format!("lottie/{}.lottie.json", node.id),
                    language: "json".to_string(),
                    content: serde_json::to_string_pretty(&lottie).unwrap_or_default(),
                });
            }
            NodeKind::BooleanGroup { fill_token, width, height, .. } => {
                if let Some(baked) = layout.baked_booleans.get(node_id) {
                    if !baked.is_empty {
                        let col = resolve_color_token(fill_token, doc.theme)
                            .map(|c| c.to_normalized_rgb())
                            .unwrap_or([0.11, 0.30, 0.85, 1.0]);
                        let w = (*width).max(baked.bounds.right()).max(32.0);
                        let h = (*height).max(baked.bounds.bottom()).max(32.0);
                        let lottie = json!({
                            "v": "5.7.14",
                            "fr": fps,
                            "ip": 0,
                            "op": total_frames,
                            "w": w,
                            "h": h,
                            "nm": node.id,
                            "ddd": 0,
                            "assets": [],
                            "layers": [{
                                "ddd": 0,
                                "ind": 1,
                                "ty": 4,
                                "nm": "baked_boolean",
                                "ks": {
                                    "o": { "a": 0, "k": 100 },
                                    "r": { "a": 0, "k": 0 },
                                    "p": { "a": 0, "k": [w * 0.5, h * 0.5, 0] },
                                    "a": { "a": 0, "k": [w * 0.5, h * 0.5, 0] },
                                    "s": { "a": 0, "k": [100, 100, 100] }
                                },
                                "shapes": [{
                                    "ty": "gr",
                                    "nm": "BooleanResult",
                                    "it": [
                                        {
                                            "ty": "sh",
                                            "nm": "flat_path",
                                            "ks": { "a": 0, "k": bezpath_to_lottie_shape(&baked.svg_path) }
                                        },
                                        {
                                            "ty": "fl",
                                            "nm": "Fill",
                                            "c": { "a": 0, "k": col },
                                            "o": { "a": 0, "k": 100 }
                                        },
                                        {
                                            "ty": "tr",
                                            "p": { "a": 0, "k": [0, 0] },
                                            "a": { "a": 0, "k": [0, 0] },
                                            "s": { "a": 0, "k": [100, 100] },
                                            "r": { "a": 0, "k": 0 },
                                            "o": { "a": 0, "k": 100 }
                                        }
                                    ]
                                }],
                                "ip": 0,
                                "op": total_frames,
                                "st": 0
                            }]
                        });
                        files.push(ExportedFile {
                            path: format!("lottie/{}.lottie.json", node.id),
                            language: "json".to_string(),
                            content: serde_json::to_string_pretty(&lottie).unwrap_or_default(),
                        });
                    }
                }
            }
            _ => {}
        }
    }

    files
}

fn sample_keyframes(keyframes: &[codesign_ir::VectorPartKeyframe], t: f32) -> (f32, f32, f32, f32, f32) {
    if keyframes.is_empty() {
        return (0.0, 1.0, 1.0, 0.0, 1.0);
    }
    let mut sorted: Vec<_> = keyframes.iter().collect();
    sorted.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap_or(std::cmp::Ordering::Equal));
    let (a, b, lt) = if t <= sorted[0].at {
        (sorted[0], sorted[0], 0.0)
    } else if t >= sorted[sorted.len() - 1].at {
        let last = sorted[sorted.len() - 1];
        (last, last, 1.0)
    } else {
        let mut p = (sorted[0], sorted[0], 0.0);
        for w in sorted.windows(2) {
            if t >= w[0].at && t <= w[1].at {
                let span = (w[1].at - w[0].at).max(1e-5);
                p = (w[0], w[1], ((t - w[0].at) / span).clamp(0.0, 1.0));
                break;
            }
        }
        p
    };
    let lerp = |x: Option<f32>, y: Option<f32>, def: f32| -> f32 {
        let vx = x.unwrap_or(def);
        let vy = y.unwrap_or(vx);
        vx + (vy - vx) * lt
    };
    (
        lerp(a.rotate_deg, b.rotate_deg, 0.0),
        lerp(a.opacity, b.opacity, 1.0),
        lerp(a.scale, b.scale, 1.0),
        lerp(a.trim_start, b.trim_start, 0.0),
        lerp(a.trim_end, b.trim_end, 1.0),
    )
}
