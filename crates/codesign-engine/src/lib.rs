pub mod engine;
pub mod motion_eval;
pub mod quality_gate;
pub mod starter;

pub use engine::*;
pub use motion_eval::*;
pub use quality_gate::*;
pub use starter::*;

#[cfg(test)]
mod tests {
    use super::*;
    use codesign_ir::*;

    #[test]
    fn test_starter_document_boots_with_zero_lint_errors() {
        let doc = build_starter_document();
        let engine = DesignEngine::new(doc);
        assert_eq!(
            engine.lint().error_count,
            0,
            "Starter doc should have 0 lint errors, got: {:?}",
            engine.lint().issues
        );
        let vlm = evaluate_visual_quality_gate(&engine);
        assert!(vlm.passed, "Starter doc should pass visual gate: {:?}", vlm);
    }

    #[test]
    fn test_apply_patch_atomicity_and_lock_protection() {
        let mut engine = DesignEngine::new(build_starter_document());
        let rev0 = engine.document().revision;

        // 1. Failing patch with mistyped token leaves doc unchanged
        let bad_req = PatchRequest {
            base_revision: rev0,
            summary: "Invalid color token".into(),
            dry_run: false,
            ops: vec![PatchOp::AddNode {
                parent_id: "main_col".into(),
                slot: None,
                index: None,
                node: make_simple_node(
                    "bad_txt",
                    "Bad",
                    NodeKind::Text {
                        content: "Oops".into(),
                        typography_token: "$type.body.md".into(),
                        color_token: "$color.bg.white".into(),
                        max_lines: None,
                        align: None,
                    },
                ),
            }],
            approved_locked_node_ids: vec![],
            auto_relock: true,
        };
        let err = engine.apply_patch(bad_req).unwrap_err();
        match err {
            PatchError::SemanticValidation(issues) => {
                assert!(issues[0].valid_candidates.contains(&"$color.bg.canvas".to_string()));
            }
            other => panic!("unexpected err: {other:?}"),
        }
        assert_eq!(engine.document().revision, rev0);
        assert!(!engine.document().nodes.contains_key("bad_txt"));

        // 2. Locked ancestor interception on `desktop_navbar` child `nav_docs_btn`
        let lock_req = PatchRequest {
            base_revision: rev0,
            summary: "Edit locked navbar child".into(),
            dry_run: false,
            ops: vec![PatchOp::UpdateNode {
                node_id: "nav_docs_btn".into(),
                name: Some("Hacked Nav Btn".into()),
                semantic_role: None,
                shared_id: None,
                layout: None,
                surface: None,
                interaction: None,
                kind: None,
            }],
            approved_locked_node_ids: vec![],
            auto_relock: true,
        };
        let lock_err = engine.apply_patch(lock_req).unwrap_err();
        match lock_err {
            PatchError::LockedSubtree { locked_node_ids, .. } => {
                assert_eq!(locked_node_ids, vec!["desktop_navbar".to_string()]);
            }
            other => panic!("unexpected err: {other:?}"),
        }

        // 3. Approve locked ancestor with auto_relock = true
        let approved_req = PatchRequest {
            base_revision: rev0,
            summary: "Approved navbar edit".into(),
            dry_run: false,
            ops: vec![PatchOp::UpdateNode {
                node_id: "nav_docs_btn".into(),
                name: Some("Updated Nav Btn".into()),
                semantic_role: None,
                shared_id: None,
                layout: None,
                surface: None,
                interaction: None,
                kind: None,
            }],
            approved_locked_node_ids: vec!["desktop_navbar".into()],
            auto_relock: true,
        };
        let res = engine.apply_patch(approved_req).unwrap();
        assert_eq!(res.relocked_node_ids, vec!["desktop_navbar".to_string()]);
        assert!(engine.document().nodes.get("desktop_navbar").unwrap().locked_by_human);
        assert_eq!(engine.document().revision, rev0 + 1);

        // 4. Stale baseRevision check
        let stale = PatchRequest {
            base_revision: rev0,
            summary: "Stale".into(),
            dry_run: false,
            ops: vec![PatchOp::UpdateTheme { theme: ThemeMode::Dark }],
            approved_locked_node_ids: vec![],
            auto_relock: true,
        };
        assert!(matches!(engine.apply_patch(stale), Err(PatchError::RevisionConflict { .. })));

        // 5. dryRun does not bump state
        let dry = PatchRequest {
            base_revision: engine.document().revision,
            summary: "Dry theme flip".into(),
            dry_run: true,
            ops: vec![PatchOp::UpdateTheme { theme: ThemeMode::Dark }],
            approved_locked_node_ids: vec![],
            auto_relock: true,
        };
        let dry_res = engine.apply_patch(dry).unwrap();
        assert!(dry_res.dry_run);
        assert_eq!(engine.document().theme, ThemeMode::Light);
    }

    #[test]
    fn test_motion_evaluate_at_and_auto_heal() {
        let mut engine = DesignEngine::new(build_starter_document());

        // Evaluate motion at t=0.0, t=0.5, t=1.0 and with reduced_motion
        let f0 = engine.evaluate_motion(InteractionState::Hover, 0.0, false);
        let f_mid = engine.evaluate_motion(InteractionState::Hover, 0.5, false);
        let f1 = engine.evaluate_motion(InteractionState::Hover, 1.0, false);
        let f_red = engine.evaluate_motion(InteractionState::Hover, 0.2, true);

        assert!(f0.node_transforms.get("kpi_1").unwrap().opacity < 0.2);
        assert!(f1.node_transforms.get("kpi_1").unwrap().opacity > 0.99);
        assert!(f_mid.vector_parts.get("hero_check_rig").unwrap()[0].trim_end > 0.1);
        // Reduced motion keeps translate_y == 0
        assert_eq!(f_red.node_transforms.get("kpi_1").unwrap().translate_y, 0.0);

        // Inject low-contrast fixed-height truncated text -> verify auto-heal fixes both!
        let rev = engine.document().revision;
        let inject = PatchRequest {
            base_revision: rev,
            summary: "Inject bad text".into(),
            dry_run: false,
            ops: vec![PatchOp::AddNode {
                parent_id: "main_col".into(),
                slot: None,
                index: None,
                node: DesignNode {
                    id: "bad_box".into(),
                    name: "BadBox".into(),
                    semantic_role: SemanticRole::Paragraph,
                    locked_by_human: false,
                    shared_id: None,
                    layout: LayoutStyle {
                        width: SizingConstraint::Fixed(200.0),
                        height: SizingConstraint::Fixed(18.0),
                        ..Default::default()
                    },
                    surface: SurfaceStyle {
                        background_token: Some("$color.brand.primary".into()),
                        ..Default::default()
                    },
                    interaction: None,
                    kind: NodeKind::Text {
                        content: "Long text inside a tiny 18px box with low contrast".into(),
                        typography_token: "$type.body.md".into(),
                        color_token: "$color.text.muted".into(),
                        max_lines: None,
                        align: None,
                    },
                },
            }],
            approved_locked_node_ids: vec![],
            auto_relock: true,
        };
        let res = engine.apply_patch(inject).unwrap();
        assert!(res.lint_summary.error_count >= 2);

        let heal = auto_heal_engine(&mut engine, 3);
        assert_eq!(heal.final_errors, 0, "auto-heal report: {heal:?}");
    }
}
