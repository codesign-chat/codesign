pub mod solver;
pub mod text_measure;

pub use solver::*;
pub use text_measure::*;

#[cfg(test)]
mod tests {
    use super::*;
    use codesign_ir::*;
    use std::collections::BTreeMap;

    #[test]
    fn test_taffy_flex_and_cjk_text_measurement() {
        let mut doc = DesignDocument::new("d1", "TestDoc");
        doc.root_screen_ids.push("scr".into());

        let text_node = DesignNode {
            id: "txt1".into(),
            name: "Headline".into(),
            semantic_role: SemanticRole::H1,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                width: SizingConstraint::Fill,
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Text {
                content: "AI-Native 确定性设计引擎：通过收窄合法解空间与真实字体排版的确定性求解实现零截断。".into(),
                typography_token: "$type.heading.md".into(),
                color_token: "$color.text.primary".into(),
                max_lines: None,
                align: None,
            },
        };

        let btn_node = DesignNode {
            id: "btn1".into(),
            name: "PrimaryCTA".into(),
            semantic_role: SemanticRole::Generic,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle::default(),
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "Button".into(),
                variant: "primary".into(),
                props: BTreeMap::from([
                    ("label".into(), serde_json::json!("Publish Design")),
                    ("size".into(), serde_json::json!("md")),
                ]),
                slots: BTreeMap::new(),
            },
        };

        let scr = DesignNode {
            id: "scr".into(),
            name: "MobileScreen".into(),
            semantic_role: SemanticRole::Screen,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                direction: FlexDirection::Column,
                gap_token: "$space.4".into(),
                padding: PaddingTokens::uniform("$space.4"),
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.bg.canvas".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::Screen {
                viewport: ViewportPreset::Mobile,
                width: 390.0,
                min_height: 600.0,
                responsive_group: None,
                children: vec!["txt1".into(), "btn1".into()],
            },
        };

        doc.nodes.insert("scr".into(), scr);
        doc.nodes.insert("txt1".into(), text_node);
        doc.nodes.insert("btn1".into(), btn_node);

        let res = solve_layout(&doc);
        let txt_box = res.boxes.get("txt1").unwrap();
        let btn_box = res.boxes.get("btn1").unwrap();
        let tm = res.text_metrics.get("txt1").unwrap();

        assert!(tm.line_count >= 2, "expected multi-line wrapping at 358px, got {}", tm.line_count);
        assert!(txt_box.height >= tm.natural_height - 0.5);
        assert!(btn_box.y >= txt_box.y + txt_box.height + 15.0);
        assert!(!tm.clipped);
    }

    #[test]
    fn test_overlay_anchor_positioning() {
        let mut doc = DesignDocument::new("d2", "OverlayTest");
        doc.root_screen_ids.push("scr".into());

        let badge = DesignNode {
            id: "bdg".into(),
            name: "CornerBadge".into(),
            semantic_role: SemanticRole::Badge,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                overlay: Some(OverlayPosition {
                    anchor: OverlayAnchor::TopRight,
                    offset_x_token: "$space.2".into(),
                    offset_y_token: "$space.2".into(),
                }),
                ..Default::default()
            },
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::ComponentInstance {
                component: "Badge".into(),
                variant: "success".into(),
                props: BTreeMap::from([("label".into(), serde_json::json!("LIVE"))]),
                slots: BTreeMap::new(),
            },
        };

        let box_node = DesignNode {
            id: "box".into(),
            name: "ParentBox".into(),
            semantic_role: SemanticRole::Card,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle {
                width: SizingConstraint::Fixed(300.0),
                height: SizingConstraint::Fixed(180.0),
                ..Default::default()
            },
            surface: SurfaceStyle {
                background_token: Some("$color.surface.card".into()),
                ..Default::default()
            },
            interaction: None,
            kind: NodeKind::Container {
                children: vec!["bdg".into()],
            },
        };

        let scr = DesignNode {
            id: "scr".into(),
            name: "Screen".into(),
            semantic_role: SemanticRole::Screen,
            locked_by_human: false,
            shared_id: None,
            layout: LayoutStyle::default(),
            surface: SurfaceStyle::default(),
            interaction: None,
            kind: NodeKind::Screen {
                viewport: ViewportPreset::Desktop,
                width: 1440.0,
                min_height: 600.0,
                responsive_group: None,
                children: vec!["box".into()],
            },
        };

        doc.nodes.insert("scr".into(), scr);
        doc.nodes.insert("box".into(), box_node);
        doc.nodes.insert("bdg".into(), badge);

        let res = solve_layout(&doc);
        let p = res.boxes.get("box").unwrap();
        let b = res.boxes.get("bdg").unwrap();
        assert!((b.x + b.width - (p.x + p.width - 8.0)).abs() < 1.0);
        assert!((b.y - (p.y + 8.0)).abs() < 1.0);
    }
}
