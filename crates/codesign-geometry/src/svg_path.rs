use kurbo::{BezPath, PathEl, Point};
use svgtypes::{PathParser, PathSegment};

/// Parses a subset of SVG path syntax (`M`, `L`, `H`, `V`, `C`, `Q`, `A`, `Z`) into `kurbo::BezPath`,
/// automatically converting elliptical arcs (`A`) to cubic Beziers for Lottie & boolean pipelines.
pub fn parse_svg_path_to_kurbo(d: &str) -> BezPath {
    let mut path = BezPath::new();
    let mut cur = Point::ZERO;
    let mut start = Point::ZERO;

    for seg in PathParser::from(d) {
        let Ok(seg) = seg else { continue };
        match seg {
            PathSegment::MoveTo { abs, x, y } => {
                let p = if abs {
                    Point::new(x, y)
                } else {
                    Point::new(cur.x + x, cur.y + y)
                };
                path.move_to(p);
                cur = p;
                start = p;
            }
            PathSegment::LineTo { abs, x, y } => {
                let p = if abs {
                    Point::new(x, y)
                } else {
                    Point::new(cur.x + x, cur.y + y)
                };
                path.line_to(p);
                cur = p;
            }
            PathSegment::HorizontalLineTo { abs, x } => {
                let nx = if abs { x } else { cur.x + x };
                let p = Point::new(nx, cur.y);
                path.line_to(p);
                cur = p;
            }
            PathSegment::VerticalLineTo { abs, y } => {
                let ny = if abs { y } else { cur.y + y };
                let p = Point::new(cur.x, ny);
                path.line_to(p);
                cur = p;
            }
            PathSegment::CurveTo {
                abs,
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                let p1 = if abs {
                    Point::new(x1, y1)
                } else {
                    Point::new(cur.x + x1, cur.y + y1)
                };
                let p2 = if abs {
                    Point::new(x2, y2)
                } else {
                    Point::new(cur.x + x2, cur.y + y2)
                };
                let p = if abs {
                    Point::new(x, y)
                } else {
                    Point::new(cur.x + x, cur.y + y)
                };
                path.curve_to(p1, p2, p);
                cur = p;
            }
            PathSegment::Quadratic { abs, x1, y1, x, y } => {
                let p1 = if abs {
                    Point::new(x1, y1)
                } else {
                    Point::new(cur.x + x1, cur.y + y1)
                };
                let p = if abs {
                    Point::new(x, y)
                } else {
                    Point::new(cur.x + x, cur.y + y)
                };
                path.quad_to(p1, p);
                cur = p;
            }
            PathSegment::EllipticalArc {
                abs,
                rx,
                ry,
                x_axis_rotation,
                large_arc,
                sweep,
                x,
                y,
            } => {
                let p = if abs {
                    Point::new(x, y)
                } else {
                    Point::new(cur.x + x, cur.y + y)
                };
                for (c1, c2, end) in
                    arc_to_cubics(cur, p, rx, ry, x_axis_rotation, large_arc, sweep)
                {
                    path.curve_to(c1, c2, end);
                }
                cur = p;
            }
            PathSegment::ClosePath { .. } => {
                path.close_path();
                cur = start;
            }
            _ => {}
        }
    }
    path
}

/// Converts an SVG elliptical arc to a sequence of cubic Bezier curves using SVG F.6.5 parameterization.
pub fn arc_to_cubics(
    p0: Point,
    p1: Point,
    rx_in: f64,
    ry_in: f64,
    phi_deg: f64,
    large_arc: bool,
    sweep: bool,
) -> Vec<(Point, Point, Point)> {
    if (p0.x - p1.x).abs() < 1e-6 && (p0.y - p1.y).abs() < 1e-6 {
        return vec![];
    }
    let mut rx = rx_in.abs();
    let mut ry = ry_in.abs();
    if rx < 1e-6 || ry < 1e-6 {
        return vec![(p0, p1, p1)];
    }

    let phi = phi_deg.to_radians();
    let (sin_phi, cos_phi) = phi.sin_cos();

    let dx2 = (p0.x - p1.x) * 0.5;
    let dy2 = (p0.y - p1.y) * 0.5;
    let x1p = cos_phi * dx2 + sin_phi * dy2;
    let y1p = -sin_phi * dx2 + cos_phi * dy2;

    let rx_sq = rx * rx;
    let ry_sq = ry * ry;
    let x1p_sq = x1p * x1p;
    let y1p_sq = y1p * y1p;

    let lambda = x1p_sq / rx_sq + y1p_sq / ry_sq;
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }

    let rx_sq = rx * rx;
    let ry_sq = ry * ry;
    let num = (rx_sq * ry_sq - rx_sq * y1p_sq - ry_sq * x1p_sq).max(0.0);
    let den = rx_sq * y1p_sq + ry_sq * x1p_sq;
    let factor = if den < 1e-12 {
        0.0
    } else {
        (num / den).sqrt() * if large_arc == sweep { -1.0 } else { 1.0 }
    };

    let cxp = factor * (rx * y1p / ry);
    let cyp = factor * -(ry * x1p / rx);

    let cx = cos_phi * cxp - sin_phi * cyp + (p0.x + p1.x) * 0.5;
    let cy = sin_phi * cxp + cos_phi * cyp + (p0.y + p1.y) * 0.5;

    fn vec_angle(ux: f64, uy: f64, vx: f64, vy: f64) -> f64 {
        let dot = ux * vx + uy * vy;
        let len = (ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt();
        let ratio = if len < 1e-12 {
            1.0
        } else {
            (dot / len).clamp(-1.0, 1.0)
        };
        let ang = ratio.acos();
        if ux * vy - uy * vx < 0.0 {
            -ang
        } else {
            ang
        }
    }

    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;

    let theta1 = vec_angle(1.0, 0.0, ux, uy);
    let mut dtheta = vec_angle(ux, uy, vx, vy);
    if !sweep && dtheta > 0.0 {
        dtheta -= std::f64::consts::TAU;
    } else if sweep && dtheta < 0.0 {
        dtheta += std::f64::consts::TAU;
    }

    let segments = (dtheta.abs() / (std::f64::consts::FRAC_PI_2)).ceil().max(1.0) as usize;
    let delta = dtheta / segments as f64;
    let t = (4.0 / 3.0) * (delta / 4.0).tan();

    let mut out = Vec::with_capacity(segments);
    let mut a1 = theta1;
    for _ in 0..segments {
        let a2 = a1 + delta;
        let (s1, c1) = a1.sin_cos();
        let (s2, c2) = a2.sin_cos();

        let ep1x = c1 - t * s1;
        let ep1y = s1 + t * c1;
        let ep2x = c2 + t * s2;
        let ep2y = s2 - t * c2;

        let map_pt = |px: f64, py: f64| -> Point {
            let x = rx * px;
            let y = ry * py;
            Point::new(cos_phi * x - sin_phi * y + cx, sin_phi * x + cos_phi * y + cy)
        };

        out.push((map_pt(ep1x, ep1y), map_pt(ep2x, ep2y), map_pt(c2, s2)));
        a1 = a2;
    }
    out
}

pub fn bezpath_to_svg_d(path: &BezPath) -> String {
    let mut s = String::new();
    for el in path.elements() {
        match el {
            PathEl::MoveTo(p) => {
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(&format!("M {:.3} {:.3}", p.x, p.y));
            }
            PathEl::LineTo(p) => {
                s.push_str(&format!(" L {:.3} {:.3}", p.x, p.y));
            }
            PathEl::QuadTo(p1, p2) => {
                s.push_str(&format!(" Q {:.3} {:.3} {:.3} {:.3}", p1.x, p1.y, p2.x, p2.y));
            }
            PathEl::CurveTo(p1, p2, p3) => {
                s.push_str(&format!(
                    " C {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
                    p1.x, p1.y, p2.x, p2.y, p3.x, p3.y
                ));
            }
            PathEl::ClosePath => {
                s.push_str(" Z");
            }
        }
    }
    s
}

/// Linearly interpolates two pre-aligned SVG paths with identical command skeletons & coordinate counts.
pub fn interpolate_svg_paths(d_from: &str, d_to: &str, t: f32) -> Option<String> {
    let p1 = parse_svg_path_to_kurbo(d_from);
    let p2 = parse_svg_path_to_kurbo(d_to);
    let e1 = p1.elements();
    let e2 = p2.elements();
    if e1.len() != e2.len() {
        return None;
    }
    let t = t.clamp(0.0, 1.0) as f64;
    let lerp = |a: Point, b: Point| -> Point { Point::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t) };

    let mut out = BezPath::new();
    for (a, b) in e1.iter().zip(e2.iter()) {
        match (a, b) {
            (PathEl::MoveTo(pa), PathEl::MoveTo(pb)) => out.move_to(lerp(*pa, *pb)),
            (PathEl::LineTo(pa), PathEl::LineTo(pb)) => out.line_to(lerp(*pa, *pb)),
            (PathEl::QuadTo(a1, a2), PathEl::QuadTo(b1, b2)) => {
                out.quad_to(lerp(*a1, *b1), lerp(*a2, *b2))
            }
            (PathEl::CurveTo(a1, a2, a3), PathEl::CurveTo(b1, b2, b3)) => {
                out.curve_to(lerp(*a1, *b1), lerp(*a2, *b2), lerp(*a3, *b3))
            }
            (PathEl::ClosePath, PathEl::ClosePath) => out.close_path(),
            _ => return None,
        }
    }
    Some(bezpath_to_svg_d(&out))
}

/// Computes total Euclidean length of an SVG path (flattened to 0.25px).
pub fn measure_svg_path_length(d: &str) -> f64 {
    let path = parse_svg_path_to_kurbo(d);
    let mut len = 0.0;
    let mut prev: Option<Point> = None;
    let mut sub_start: Option<Point> = None;
    kurbo::flatten(path.elements().iter().copied(), 0.25, |el| match el {
        PathEl::MoveTo(p) => {
            prev = Some(p);
            sub_start = Some(p);
        }
        PathEl::LineTo(p) => {
            if let Some(a) = prev {
                len += a.distance(p);
            }
            prev = Some(p);
        }
        PathEl::ClosePath => {
            if let (Some(a), Some(s)) = (prev, sub_start) {
                len += a.distance(s);
            }
            prev = sub_start;
        }
        _ => {}
    });
    len
}

/// Extracts a trimmed SVG path segment `[trim_start, trim_end]` in normalized `0.0..=1.0` range.
pub fn trim_svg_path(d: &str, trim_start: f32, trim_end: f32) -> String {
    let s = trim_start.clamp(0.0, 1.0) as f64;
    let e = trim_end.clamp(0.0, 1.0) as f64;
    if s <= 0.001 && e >= 0.999 {
        return d.to_string();
    }
    if e <= s + 1e-4 {
        return String::new();
    }
    let path = parse_svg_path_to_kurbo(d);
    let mut pts: Vec<Point> = Vec::new();
    let mut sub_start: Option<Point> = None;
    kurbo::flatten(path.elements().iter().copied(), 0.25, |el| match el {
        PathEl::MoveTo(p) => {
            pts.push(p);
            sub_start = Some(p);
        }
        PathEl::LineTo(p) => pts.push(p),
        PathEl::ClosePath => {
            if let Some(sp) = sub_start {
                pts.push(sp);
            }
        }
        _ => {}
    });
    if pts.len() < 2 {
        return String::new();
    }
    let mut cum = Vec::with_capacity(pts.len());
    cum.push(0.0f64);
    let mut total = 0.0;
    for w in pts.windows(2) {
        total += w[0].distance(w[1]);
        cum.push(total);
    }
    if total < 1e-6 {
        return String::new();
    }
    let d_start = s * total;
    let d_end = e * total;
    let mut out = BezPath::new();
    let mut started = false;
    for i in 0..pts.len() - 1 {
        let a = pts[i];
        let b = pts[i + 1];
        let da = cum[i];
        let db = cum[i + 1];
        if db < d_start || da > d_end {
            continue;
        }
        let seg_len = (db - da).max(1e-9);
        let t0 = ((d_start - da) / seg_len).clamp(0.0, 1.0);
        let t1 = ((d_end - da) / seg_len).clamp(0.0, 1.0);
        let p0 = Point::new(a.x + (b.x - a.x) * t0, a.y + (b.y - a.y) * t0);
        let p1 = Point::new(a.x + (b.x - a.x) * t1, a.y + (b.y - a.y) * t1);
        if !started {
            out.move_to(p0);
            started = true;
        }
        out.line_to(p1);
    }
    bezpath_to_svg_d(&out)
}
