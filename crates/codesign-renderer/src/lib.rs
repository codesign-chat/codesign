pub mod raster;
pub mod som;
pub mod svg_builder;

pub use raster::*;
pub use som::*;
pub use svg_builder::*;

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    use codesign_engine::{build_starter_document, evaluate_at, DesignEngine};
    use codesign_ir::*;
    use codesign_layout::solve_layout;
    use codesign_linter::{lint_document, LintSeverity};

    #[test]
    fn test_snapshot_png_and_som_and_filmstrip() {
        let engine = DesignEngine::new(build_starter_document());
        let frame = engine.evaluate_motion(InteractionState::Default, 1.0, false);

        let snap = render_snapshot(
            engine.document(),
            engine.layout(),
            engine.lint(),
            &frame,
            Some("screen_desktop"),
            true,
            true,
        )
        .unwrap();

        let png_bytes = B64.decode(&snap.png_base64).unwrap();
        assert_eq!(&png_bytes[0..8], b"\x89PNG\r\n\x1a\n");
        assert!(snap.width == 1440);
        assert!(!snap.annotations.is_empty(), "expected landmark annotations S1..Sn");

        let strip = render_filmstrip(
            engine.document(),
            engine.layout(),
            engine.lint(),
            Some("hero_check_rig"),
            &[0.0, 0.5, 1.0],
            InteractionState::Default,
            false,
        )
        .unwrap();
        let strip_bytes = B64.decode(&strip.png_base64).unwrap();
        assert_eq!(&strip_bytes[0..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(strip.frames.len(), 3);
    }

    #[test]
    fn test_tall_page_1440_120_slicing() {
        let mut doc = DesignDocument::new("tall", "TallPage");
        doc.root_screen_ids.push("scr".into());
        doc.nodes.insert(
            "scr".into(),
            DesignNode {
                id: "scr".into(),
                name: "TallScreen".into(),
                semantic_role: SemanticRole::Screen,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle {
                    padding: PaddingTokens::uniform("$space.6"),
                    ..Default::default()
                },
                surface: SurfaceStyle {
                    background_token: Some("$color.bg.canvas".into()),
                    ..Default::default()
                },
                interaction: None,
                kind: NodeKind::Screen {
                    viewport: ViewportPreset::Desktop,
                    width: 1440.0,
                    min_height: 2200.0,
                    responsive_group: None,
                    children: vec!["title".into()],
                },
            },
        );
        doc.nodes.insert(
            "title".into(),
            DesignNode {
                id: "title".into(),
                name: "Title".into(),
                semantic_role: SemanticRole::H1,
                locked_by_human: false,
                shared_id: None,
                layout: LayoutStyle::default(),
                surface: SurfaceStyle::default(),
                interaction: None,
                kind: NodeKind::Text {
                    content: "Tall Landing Page".into(),
                    typography_token: "$type.display.lg".into(),
                    color_token: "$color.text.primary".into(),
                    max_lines: None,
                    align: None,
                },
            },
        );
        let layout = solve_layout(&doc);
        let lint = lint_document(&doc, &layout, None, LintSeverity::Info);
        let frame = evaluate_at(&doc, &layout, InteractionState::Default, 1.0, false);

        let snap = render_snapshot(&doc, &layout, &lint, &frame, Some("scr"), false, false).unwrap();
        assert_eq!(snap.height, 2200);
        assert_eq!(snap.slices.len(), 2);
        assert_eq!(snap.slices[0].offset_y, 0);
        assert_eq!(snap.slices[0].height, 1440);
        assert_eq!(snap.slices[1].offset_y, 1320); // 1440 - 120px overlap!
    }
}
