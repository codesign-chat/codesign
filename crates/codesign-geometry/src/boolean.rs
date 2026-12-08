use crate::bounds::RectBox;
use codesign_ir::{BooleanOp, PrimitiveShape};
use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay::{Overlay, ShapeType};
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::i_float::int::point::IntPoint;
use kurbo::{BezPath, PathEl, Point, Rect, RoundedRect, Shape};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::f64::consts::TAU;
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, OnceLock};

const SCALE: f64 = 1024.0;
const FLATTEN_TOLERANCE: f64 = 0.25;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedBooleanPath {
    pub svg_path: String,
    pub area: f64,
    pub bounds: RectBox,
    pub is_empty: bool,
    pub content_hash: u64,
    pub contour_count: usize,
}

fn cache() -> &'static Mutex<HashMap<u64, BakedBooleanPath>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, BakedBooleanPath>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn hash_inputs(op: BooleanOp, shapes: &[PrimitiveShape]) -> u64 {
    let mut h = DefaultHasher::new();
    std::mem::discriminant(&op).hash(&mut h);
    for s in shapes {
        match s {
            PrimitiveShape::Rect {
                x,
                y,
                width,
                height,
                rx,
            } => {
                0u8.hash(&mut h);
                x.to_bits().hash(&mut h);
                y.to_bits().hash(&mut h);
                width.to_bits().hash(&mut h);
                height.to_bits().hash(&mut h);
                rx.to_bits().hash(&mut h);
            }
            PrimitiveShape::Circle { cx, cy, r } => {
                1u8.hash(&mut h);
                cx.to_bits().hash(&mut h);
                cy.to_bits().hash(&mut h);
                r.to_bits().hash(&mut h);
            }
            PrimitiveShape::Ellipse { cx, cy, rx, ry } => {
                2u8.hash(&mut h);
                cx.to_bits().hash(&mut h);
                cy.to_bits().hash(&mut h);
                rx.to_bits().hash(&mut h);
                ry.to_bits().hash(&mut h);
            }
            PrimitiveShape::Polygon {
                cx,
                cy,
                radius,
                sides,
            } => {
                3u8.hash(&mut h);
                cx.to_bits().hash(&mut h);
                cy.to_bits().hash(&mut h);
                radius.to_bits().hash(&mut h);
                sides.hash(&mut h);
            }
            PrimitiveShape::Star {
                cx,
                cy,
                outer_radius,
                inner_radius,
                points,
            } => {
                4u8.hash(&mut h);
                cx.to_bits().hash(&mut h);
                cy.to_bits().hash(&mut h);
                outer_radius.to_bits().hash(&mut h);
                inner_radius.to_bits().hash(&mut h);
                points.hash(&mut h);
            }
        }
    }
    h.finish()
}

pub fn primitive_to_bezpath(shape: &PrimitiveShape) -> BezPath {
    match *shape {
        PrimitiveShape::Rect {
            x,
            y,
            width,
            height,
            rx,
        } => {
            let r = Rect::new(x as f64, y as f64, (x + width) as f64, (y + height) as f64);
            if rx > 0.01 {
                RoundedRect::from_rect(r, rx as f64).to_path(0.1)
            } else {
                r.to_path(0.1)
            }
        }
        PrimitiveShape::Circle { cx, cy, r } => {
            kurbo::Circle::new((cx as f64, cy as f64), r.max(0.0) as f64).to_path(0.1)
        }
        PrimitiveShape::Ellipse { cx, cy, rx, ry } => {
            kurbo::Ellipse::new((cx as f64, cy as f64), (rx.max(0.0) as f64, ry.max(0.0) as f64), 0.0)
                .to_path(0.1)
        }
        PrimitiveShape::Polygon {
            cx,
            cy,
            radius,
            sides,
        } => {
            let n = sides.max(3) as usize;
            let mut path = BezPath::new();
            for i in 0..n {
                let angle = -std::f64::consts::FRAC_PI_2 + (i as f64) * TAU / (n as f64);
                let pt = Point::new(
                    cx as f64 + (radius as f64) * angle.cos(),
                    cy as f64 + (radius as f64) * angle.sin(),
                );
                if i == 0 {
                    path.move_to(pt);
                } else {
                    path.line_to(pt);
                }
            }
            path.close_path();
            path
        }
        PrimitiveShape::Star {
            cx,
            cy,
            outer_radius,
            inner_radius,
            points,
        } => {
            let n = points.max(3) as usize;
            let mut path = BezPath::new();
            for i in 0..(n * 2) {
                let r = if i % 2 == 0 {
                    outer_radius as f64
                } else {
                    inner_radius as f64
                };
                let angle = -std::f64::consts::FRAC_PI_2 + (i as f64) * TAU / ((n * 2) as f64);
                let pt = Point::new(cx as f64 + r * angle.cos(), cy as f64 + r * angle.sin());
                if i == 0 {
                    path.move_to(pt);
                } else {
                    path.line_to(pt);
                }
            }
            path.close_path();
            path
        }
    }
}

fn flatten_to_contours(path: &BezPath) -> Vec<Vec<IntPoint>> {
    let mut contours: Vec<Vec<IntPoint>> = Vec::new();
    let mut current: Vec<IntPoint> = Vec::new();

    kurbo::flatten(path.elements().iter().copied(), FLATTEN_TOLERANCE, |el| match el {
        PathEl::MoveTo(p) => {
            if current.len() >= 3 {
                contours.push(std::mem::take(&mut current));
            } else {
                current.clear();
            }
            current.push(IntPoint::new(
                (p.x * SCALE).round() as i32,
                (p.y * SCALE).round() as i32,
            ));
        }
        PathEl::LineTo(p) => {
            let pt = IntPoint::new((p.x * SCALE).round() as i32, (p.y * SCALE).round() as i32);
            if current.last().copied() != Some(pt) {
                current.push(pt);
            }
        }
        PathEl::ClosePath => {
            if current.len() >= 3 {
                if current.first() == current.last() {
                    current.pop();
                }
                if current.len() >= 3 {
                    contours.push(std::mem::take(&mut current));
                }
            }
            current.clear();
        }
        _ => {}
    });

    if current.len() >= 3 {
        contours.push(current);
    }
    contours
}

fn contour_signed_area(contour: &[IntPoint]) -> f64 {
    if contour.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    for i in 0..contour.len() {
        let a = contour[i];
        let b = contour[(i + 1) % contour.len()];
        let ax = a.x as f64 / SCALE;
        let ay = a.y as f64 / SCALE;
        let bx = b.x as f64 / SCALE;
        let by = b.y as f64 / SCALE;
        sum += ax * by - bx * ay;
    }
    sum * 0.5
}

fn run_pair_op(
    subj: &[Vec<IntPoint>],
    clip: &[Vec<IntPoint>],
    op: BooleanOp,
) -> Vec<Vec<Vec<IntPoint>>> {
    let mut overlay = Overlay::new(
        subj.iter().map(|c| c.len()).sum::<usize>() + clip.iter().map(|c| c.len()).sum::<usize>(),
    );
    for c in subj {
        overlay.add_contour(c, ShapeType::Subject);
    }
    for c in clip {
        overlay.add_contour(c, ShapeType::Clip);
    }
    let rule = match op {
        BooleanOp::Union => OverlayRule::Union,
        BooleanOp::Subtract => OverlayRule::Difference,
        BooleanOp::Intersect => OverlayRule::Intersect,
        BooleanOp::Exclude => OverlayRule::Xor,
    };
    overlay.overlay(rule, FillRule::EvenOdd)
}

/// Evaluates a non-destructive BooleanGroup using `kurbo` 0.25px curve flattening + `i_overlay` integer boolean kernel,
/// caching baked SVG paths by content hash.
pub fn bake_boolean_group(op: BooleanOp, shapes: &[PrimitiveShape]) -> BakedBooleanPath {
    let content_hash = hash_inputs(op, shapes);
    if let Ok(guard) = cache().lock() {
        if let Some(hit) = guard.get(&content_hash) {
            return hit.clone();
        }
    }

    let result = compute_boolean_uncached(op, shapes, content_hash);
    if let Ok(mut guard) = cache().lock() {
        guard.insert(content_hash, result.clone());
    }
    result
}

pub fn boolean_cache_contains(op: BooleanOp, shapes: &[PrimitiveShape]) -> bool {
    let content_hash = hash_inputs(op, shapes);
    cache()
        .lock()
        .map(|g| g.contains_key(&content_hash))
        .unwrap_or(false)
}

fn compute_boolean_uncached(
    op: BooleanOp,
    shapes: &[PrimitiveShape],
    content_hash: u64,
) -> BakedBooleanPath {
    if shapes.is_empty() {
        return BakedBooleanPath {
            svg_path: String::new(),
            area: 0.0,
            bounds: RectBox::default(),
            is_empty: true,
            content_hash,
            contour_count: 0,
        };
    }

    let first = flatten_to_contours(&primitive_to_bezpath(&shapes[0]));
    let mut current_shapes: Vec<Vec<Vec<IntPoint>>> = if first.is_empty() {
        vec![]
    } else {
        vec![first]
    };

    for shape in &shapes[1..] {
        let subj_contours: Vec<Vec<IntPoint>> = current_shapes
            .iter()
            .flat_map(|sh| sh.iter().cloned())
            .collect();
        let clip_contours = flatten_to_contours(&primitive_to_bezpath(shape));
        if subj_contours.is_empty() {
            current_shapes = match op {
                BooleanOp::Union | BooleanOp::Exclude if !clip_contours.is_empty() => {
                    vec![clip_contours]
                }
                _ => vec![],
            };
            continue;
        }
        if clip_contours.is_empty() {
            if matches!(op, BooleanOp::Intersect) {
                current_shapes.clear();
            }
            continue;
        }
        current_shapes = run_pair_op(&subj_contours, &clip_contours, op);
    }

    let mut total_area = 0.0f64;
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut svg_d = String::new();
    let mut contour_count = 0usize;

    for shape in &current_shapes {
        for (ci, contour) in shape.iter().enumerate() {
            if contour.len() < 3 {
                continue;
            }
            contour_count += 1;
            let signed = contour_signed_area(contour).abs();
            // Outer ring is index 0, holes are ci > 0 in i_overlay IntShape
            if ci == 0 {
                total_area += signed;
            } else {
                total_area = (total_area - signed).max(0.0);
            }

            for (pi, pt) in contour.iter().enumerate() {
                let x = pt.x as f64 / SCALE;
                let y = pt.y as f64 / SCALE;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
                if pi == 0 {
                    if !svg_d.is_empty() {
                        svg_d.push(' ');
                    }
                    svg_d.push_str(&format!("M {:.2} {:.2}", x, y));
                } else {
                    svg_d.push_str(&format!(" L {:.2} {:.2}", x, y));
                }
            }
            svg_d.push_str(" Z");
        }
    }

    let is_empty = total_area <= 0.01 || svg_d.is_empty();
    let bounds = if is_empty || !min_x.is_finite() {
        RectBox::default()
    } else {
        RectBox::new(
            min_x as f32,
            min_y as f32,
            (max_x - min_x).max(0.0) as f32,
            (max_y - min_y).max(0.0) as f32,
        )
    };

    BakedBooleanPath {
        svg_path: svg_d,
        area: total_area,
        bounds,
        is_empty,
        content_hash,
        contour_count,
    }
}
