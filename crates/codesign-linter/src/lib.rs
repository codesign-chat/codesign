pub mod rules;

pub use rules::*;

#[cfg(test)]
mod tests {
    use super::*;
    use codesign_ir::*;
    use codesign_layout::solve_layout;
    use std::collections::{BTreeMap, HashSet};

    fn base_doc_with_screen(viewport: ViewportPreset) -> DesignDocument {
        let mut doc = DesignDocument::new("test", "LintTest");
        doc.root_screen_ids.push("scr".into());
        doc.nodes.insert(
            "scr".into(),
            DesignNode {
                id: "scr".into(),
                name: "Screen".into(),
                semantic_role: SemanticRole::Screen,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    padding: PaddingTokens::uniform("$space.4"),
                    gap_token: "$space.4".to_string(),
                    ..Default::default()
                },
                surface: SurfaceStyle {
                    background_token: Some("$color.bg.canvas".into()),
                    ..Default::default()
                },
                interaction: None,
                kind: NodeKind::Screen {
                    viewport,
                    width: viewport.default_width(),
                    min_height: 600.0,
                    responsive_group: None,
                    children: vec![],
                },
            },
        );
        doc
    }

    fn push_to_screen(doc: &mut DesignDocument, node: DesignNode) {
        let id = node.id.clone();
        doc.nodes.insert(id.clone(), node);
        if let Some(scr) = doc.nodes.get_mut("scr") {
            if let NodeKind::Screen { children, .. } = &mut scr.kind {
                children.push(id);
            }
        }
    }

    #[test]
    fn test_all_static_and_boolean_and_shadow_rules() {
        let mut doc = base_doc_with_screen(ViewportPreset::Mobile);

        // 1. Low contrast text + clipped height + inverted H2 > H1
        push_to_screen(
            &mut doc,
            DesignNode {
                id: "h1".into(),
                name: "H1".into(),
                semantic_role: SemanticRole::H1,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle::default(),
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::Text {
                    content: "Small H1".into(),
                    typography_token: "$type.body.md".into(),
                    color_token: "$color.text.primary".into(),
                    max_lines: None,
                    align: None,
                },
            },
        );
        push_to_screen(
            &mut doc,
            DesignNode {
                id: "bad_txt".into(),
                name: "BadText".into(),
                semantic_role: SemanticRole::H2,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    width: SizingConstraint::Fixed(180.0),
                    height: SizingConstraint::Fixed(20.0),
                    ..Default::default()
                },
                surface: SurfaceStyle {
                    background_token: Some("$color.brand.primary".into()),
                    ..Default::default()
                },
                interaction: None,
                kind: NodeKind::Text {
                    content: "This is a very long heading text that will definitely overflow 20px height".into(),
                    typography_token: "$type.heading.lg".into(),
                    color_token: "$color.text.muted".into(), // low contrast on brand.primary!
                    max_lines: None,
                    align: None,
                },
            },
        );

        // 2. Button with wrapped label + small touch target on mobile
        push_to_screen(
            &mut doc,
            DesignNode {
                id: "bad_btn".into(),
                name: "BadBtn".into(),
                semantic_role: SemanticRole::Generic,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    width: SizingConstraint::Fixed(80.0),
                    height: SizingConstraint::Fixed(32.0),
                    ..Default::default()
                },
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::ComponentInstance {
                    component: "Button".into(),
                    variant: "primary".into(),
                    props: BTreeMap::from([
                        ("label".into(), serde_json::json!("Save All Configuration Changes Now")),
                        ("size".into(), serde_json::json!("sm")),
                    ]),
                    slots: BTreeMap::new(),
                },
            },
        );

        // 3. Overflowing child + clipped shadow parent + depth>=2 single-child unstyled wrapper
        push_to_screen(
            &mut doc,
            DesignNode {
                id: "clip_parent".into(),
                name: "ClipParent".into(),
                semantic_role: SemanticRole::Section,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    width: SizingConstraint::Fixed(200.0),
                    overflow: OverflowBehavior::Clip,
                    ..Default::default()
                },
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::Container {
                    children: vec!["unstyled_wrapper".into(), "direct_shadow_card".into()],
                },
            },
        );
        doc.nodes.insert(
            "direct_shadow_card".into(),
            DesignNode {
                id: "direct_shadow_card".into(),
                name: "DirectShadowCard".into(),
                semantic_role: SemanticRole::Card,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    width: SizingConstraint::Fixed(180.0),
                    height: SizingConstraint::Fixed(48.0),
                    ..Default::default()
                },
                surface: SurfaceStyle {
                    background_token: Some("$color.surface.card".into()),
                    shadow_token: Some("$shadow.lg".into()),
                    ..Default::default()
                },
                interaction: None,
                kind: NodeKind::Container { children: vec![] },
            },
        );
        doc.nodes.insert(
            "unstyled_wrapper".into(),
            DesignNode {
                id: "unstyled_wrapper".into(),
                name: "UnstyledWrapper".into(),
                semantic_role: SemanticRole::Generic,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle::default(),
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::Container {
                    children: vec!["wide_child".into()],
                },
            },
        );
        doc.nodes.insert(
            "wide_child".into(),
            DesignNode {
                id: "wide_child".into(),
                name: "WideChild".into(),
                semantic_role: SemanticRole::Card,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    width: SizingConstraint::Fixed(260.0),
                    height: SizingConstraint::Fixed(48.0),
                    ..Default::default()
                },
                surface: SurfaceStyle {
                    background_token: Some("$color.surface.card".into()),
                    shadow_token: Some("$shadow.lg".into()),
                    ..Default::default()
                },
                interaction: None,
                kind: NodeKind::Container { children: vec![] },
            },
        );

        // 4. Empty boolean group
        push_to_screen(
            &mut doc,
            DesignNode {
                id: "empty_bool".into(),
                name: "EmptyBool".into(),
                semantic_role: SemanticRole::Generic,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle::default(),
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::BooleanGroup {
                    op: BooleanOp::Intersect,
                    shapes: vec![
                        PrimitiveShape::Circle { cx: 10.0, cy: 10.0, r: 8.0 },
                        PrimitiveShape::Circle { cx: 60.0, cy: 60.0, r: 8.0 },
                    ],
                    fill_token: "$color.brand.primary".into(),
                    stroke_token: None,
                    width: 80.0,
                    height: 80.0,
                },
            },
        );

        // 5. Sibling collision pair (tested via Sweep-and-Prune on overlapping computed boxes)
        push_to_screen(
            &mut doc,
            DesignNode {
                id: "collide_row".into(),
                name: "CollideRow".into(),
                semantic_role: SemanticRole::Section,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    direction: FlexDirection::Row,
                    width: SizingConstraint::Fixed(100.0),
                    ..Default::default()
                },
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::Container {
                    children: vec!["sib_a".into(), "sib_b".into()],
                },
            },
        );
        doc.nodes.insert(
            "sib_a".into(),
            DesignNode {
                id: "sib_a".into(),
                name: "SibA".into(),
                semantic_role: SemanticRole::Generic,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle::default(),
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::Container { children: vec![] },
            },
        );
        doc.nodes.insert(
            "sib_b".into(),
            DesignNode {
                id: "sib_b".into(),
                name: "SibB".into(),
                semantic_role: SemanticRole::Generic,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle::default(),
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::Container { children: vec![] },
            },
        );

        let mut layout = solve_layout(&doc);
        // Simulate sibling collision (overlapping non-overlay sibling ComputedBoxes)
        if let (Some(ba), Some(bb)) = (layout.boxes.get("sib_a").cloned(), layout.boxes.get_mut("sib_b")) {
            bb.x = ba.x + 10.0;
            bb.y = ba.y;
            bb.width = 80.0;
            bb.height = 40.0;
        }
        if let Some(ba) = layout.boxes.get_mut("sib_a") {
            ba.width = 80.0;
            ba.height = 40.0;
        }

        let report = lint_document(&doc, &layout, None, LintSeverity::Info);
        let rules: HashSet<String> = report.issues.iter().map(|i| i.rule_id.clone()).collect();

        assert!(rules.contains("TEXT_TRUNCATED"), "got {:?}", rules);
        assert!(rules.contains("CONTRAST_BELOW_WCAG_AA"), "got {:?}", rules);
        assert!(rules.contains("HEADING_HIERARCHY_INVERTED"), "got {:?}", rules);
        assert!(rules.contains("BUTTON_TEXT_WRAPPED"), "got {:?}", rules);
        assert!(rules.contains("TOUCH_TARGET_TOO_SMALL"), "got {:?}", rules);
        assert!(rules.contains("CHILD_OVERFLOW_PARENT"), "got {:?}", rules);
        assert!(rules.contains("SHADOW_CLIPPED_BY_PARENT"), "got {:?}", rules);
        assert!(rules.contains("EMPTY_BOOLEAN_RESULT"), "got {:?}", rules);
        assert!(rules.contains("EXCESSIVE_NESTING_DEPTH"), "got {:?}", rules);
        assert!(rules.contains("SIBLING_COLLISION"), "got {:?}", rules);
    }

    #[test]
    fn test_motion_linter_rules() {
        let mut doc = base_doc_with_screen(ViewportPreset::Desktop);
        push_to_screen(
            &mut doc,
            DesignNode {
                id: "vec1".into(),
                name: "Bell".into(),
                semantic_role: SemanticRole::Generic,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle::default(),
                surface: SurfaceStyle::default(),
                interaction: Some(NodeInteraction {
                    states: BTreeMap::new(),
                    on_click: None,
                    transition: TransitionSpec {
                        duration_token: "$duration.slow".into(), // 520ms > 350ms
                        easing_token: "$easing.standard".into(),
                    },
                }),
                kind: NodeKind::Vector {
                    asset_key: "$vector.bell".into(),
                    size: 24.0,
                    color_token: None,
                },
            },
        );
        doc.motion.vector_animations.push(VectorRigAnimation {
            node_id: "vec1".into(),
            tracks: vec![
                VectorPartTrack {
                    part_id: "nonexistent_part".into(),
                    keyframes: vec![VectorPartKeyframe {
                        at: 1.0,
                        rotate_deg: None,
                        scale: None,
                        translate_x: None,
                        translate_y: None,
                        opacity: Some(0.0), // resting state invisible!
                        trim_start: None,
                        trim_end: None,
                        morph_to: None,
                    }],
                    duration_token: "$duration.fast".into(),
                    easing_token: "$easing.standard".into(),
                    loop_infinite: false,
                },
            ],
        });
        doc.motion.choreography_tracks.push(ChoreographyTrack {
            id: "tr1".into(),
            screen_id: "scr".into(),
            name: "HeavyEntrance".into(),
            mode: ChoreographyMode::Sequence,
            stagger_token: None,
            items: vec![
                ChoreographyItem {
                    node_id: "vec1".into(),
                    preset: ChoreographyPreset::FadeUp,
                    duration_token: "$duration.ambient".into(), // 1800ms > 1200ms
                    easing_token: "$easing.enter".into(),
                    delay_ms: 0,
                    loop_infinite: true,
                    extra_properties: vec!["width".into()], // non-GPU!
                },
                ChoreographyItem {
                    node_id: "vec1".into(),
                    preset: ChoreographyPreset::ScaleIn,
                    duration_token: "$duration.fast".into(),
                    easing_token: "$easing.enter".into(),
                    delay_ms: 0,
                    loop_infinite: true,
                    extra_properties: vec![],
                },
                ChoreographyItem {
                    node_id: "vec1".into(),
                    preset: ChoreographyPreset::FadeIn,
                    duration_token: "$duration.fast".into(),
                    easing_token: "$easing.enter".into(),
                    delay_ms: 0,
                    loop_infinite: true,
                    extra_properties: vec![],
                },
            ],
        });

        let layout = solve_layout(&doc);
        let report = lint_document(&doc, &layout, None, LintSeverity::Info);
        let rules: HashSet<String> = report.issues.iter().map(|i| i.rule_id.clone()).collect();

        assert!(rules.contains("DURATION_OUT_OF_BUDGET"), "got {:?}", rules);
        assert!(rules.contains("INVALID_VECTOR_PART"), "got {:?}", rules);
        assert!(rules.contains("RESTING_STATE_BROKEN"), "got {:?}", rules);
        assert!(rules.contains("MOTION_OVERLOAD"), "got {:?}", rules);
        assert!(rules.contains("NON_GPU_MOTION_PROPERTY"), "got {:?}", rules);
        assert!(rules.contains("REDUCED_MOTION_FALLBACK"), "got {:?}", rules);
    }
}
