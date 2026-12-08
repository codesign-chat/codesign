pub mod boolean;
pub mod bounds;
pub mod svg_path;

pub use boolean::*;
pub use bounds::*;
pub use svg_path::*;

#[cfg(test)]
mod tests {
    use super::*;
    use codesign_ir::{BooleanOp, PrimitiveShape, SurfaceStyle, ThemeMode};
    use kurbo::PathEl;

    #[test]
    fn test_boolean_operations_and_hash_cache() {
        let shapes = vec![
            PrimitiveShape::Rect {
                x: 0.0,
                y: 0.0,
                width: 40.0,
                height: 40.0,
                rx: 0.0,
            },
            PrimitiveShape::Rect {
                x: 20.0,
                y: 0.0,
                width: 40.0,
                height: 40.0,
                rx: 0.0,
            },
        ];
        let union = bake_boolean_group(BooleanOp::Union, &shapes);
        assert!(!union.is_empty);
        assert!((union.area - 2400.0).abs() < 2.0, "union area {}", union.area);
        assert!(boolean_cache_contains(BooleanOp::Union, &shapes));

        let inter = bake_boolean_group(BooleanOp::Intersect, &shapes);
        assert!(!inter.is_empty);
        assert!((inter.area - 800.0).abs() < 2.0);

        let sub = bake_boolean_group(BooleanOp::Subtract, &shapes);
        assert!(!sub.is_empty);
        assert!((sub.area - 800.0).abs() < 2.0);

        let excl = bake_boolean_group(BooleanOp::Exclude, &shapes);
        assert!(!excl.is_empty);
        assert!((excl.area - 1600.0).abs() < 2.0);
    }

    #[test]
    fn test_empty_boolean_result_detection() {
        let disjoint = vec![
            PrimitiveShape::Circle { cx: 10.0, cy: 10.0, r: 8.0 },
            PrimitiveShape::Circle { cx: 60.0, cy: 60.0, r: 8.0 },
        ];
        let inter = bake_boolean_group(BooleanOp::Intersect, &disjoint);
        assert!(inter.is_empty);
        assert!(inter.area <= 0.01);

        let full_sub = vec![
            PrimitiveShape::Rect { x: 10.0, y: 10.0, width: 20.0, height: 20.0, rx: 0.0 },
            PrimitiveShape::Rect { x: 0.0, y: 0.0, width: 50.0, height: 50.0, rx: 0.0 },
        ];
        let sub = bake_boolean_group(BooleanOp::Subtract, &full_sub);
        assert!(sub.is_empty);
    }

    #[test]
    fn test_paint_bounds_shadow_expansion() {
        let rect = RectBox::new(100.0, 100.0, 200.0, 120.0);
        let surface = SurfaceStyle {
            shadow_token: Some("$shadow.lg".to_string()),
            ..Default::default()
        };
        let pb = expand_paint_bounds(rect, &surface, ThemeMode::Light);
        // $shadow.lg first layer: dx=0, dy=12, blur=24, spread=-4 => expand = 12 + 2.5*24 = 72
        assert!(pb.x < rect.x - 50.0);
        assert!(pb.bottom() > rect.bottom() + 70.0);
    }

    #[test]
    fn test_arc_to_cubic_and_trim_and_morph() {
        let path = parse_svg_path_to_kurbo("M 10 20 A 10 10 0 0 1 30 20");
        assert!(path.elements().iter().any(|e| matches!(e, PathEl::CurveTo(_, _, _))));

        let trimmed = trim_svg_path("M 0 0 L 100 0", 0.0, 0.5);
        assert!(trimmed.contains("50.000"));

        let morphed = interpolate_svg_paths("M 4 6 L 20 6", "M 5 5 L 19 19", 0.5).unwrap();
        assert!(morphed.contains("4.500"));
    }
}
