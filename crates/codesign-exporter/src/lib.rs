pub mod lottie;
pub mod motion_react;
pub mod react_tailwind;

pub use lottie::*;
pub use motion_react::*;
pub use react_tailwind::*;

#[cfg(test)]
mod tests {
    use super::*;
    use codesign_engine::{build_starter_document, DesignEngine};

    #[test]
    fn test_deterministic_react_motion_and_lottie_exports() {
        let engine = DesignEngine::new(build_starter_document());
        let doc = engine.document();
        let layout = engine.layout();

        // 1. Byte-level reproducibility for React + Tailwind v4
        let react_a = compile_react_tailwind(doc, layout);
        let react_b = compile_react_tailwind(doc, layout);
        assert_eq!(serde_json::to_string(&react_a).unwrap(), serde_json::to_string(&react_b).unwrap());

        assert!(react_a.iter().any(|f| f.path == "styles/tokens.css" && f.content.contains("@theme")));
        assert!(react_a.iter().any(|f| f.path == "components/ui/Card.tsx" && f.content.contains("{children}")));
        let merged = react_a
            .iter()
            .find(|f| f.path.contains("ResponsivePage.tsx"))
            .expect("expected merged desktop+mobile responsive page");
        assert!(merged.content.contains("lg:grid-cols-"));
        assert!(merged.content.contains("flex-1 min-w-0"));

        // 2. motion/react output checks
        let motion_files = compile_motion_react(doc);
        let layer = motion_files
            .iter()
            .find(|f| f.path == "pages/MotionInteractiveLayer.tsx")
            .unwrap();
        assert!(layer.content.contains("layoutId="));
        assert!(layer.content.contains("whileHover="));
        assert!(layer.content.contains("transformBox: \"view-box\""));
        assert!(layer.content.contains("useReducedMotion"));

        // 3. Lottie JSON 5.7+ checks
        let lottie_files = compile_lottie_json(doc, layout);
        let check_lottie = lottie_files
            .iter()
            .find(|f| f.path == "lottie/hero_check_rig.lottie.json")
            .unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&check_lottie.content).unwrap();
        assert_eq!(parsed["v"], "5.7.14");
        let layer0 = &parsed["layers"][0];
        assert_eq!(layer0["ks"]["a"]["k"], json_pivot_12());
        let items = layer0["shapes"][0]["it"].as_array().unwrap();
        assert!(items.iter().any(|i| i["ty"] == "tm"));

        let bool_lottie = lottie_files
            .iter()
            .find(|f| f.path == "lottie/hero_bool_mark.lottie.json")
            .unwrap();
        let bool_parsed: serde_json::Value = serde_json::from_str(&bool_lottie.content).unwrap();
        assert_eq!(bool_parsed["layers"][0]["shapes"][0]["it"][0]["ty"], "sh");
    }

    fn json_pivot_12() -> serde_json::Value {
        serde_json::json!([12.0, 12.0, 0])
    }
}
