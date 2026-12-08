use crate::react_tailwind::ExportedFile;
use codesign_ir::{
    resolve_duration_token, resolve_easing_token, resolve_stagger_token, resolve_vector_rig,
    ChoreographyMode, DesignDocument, EasingKind, InteractionState, NodeKind, DURATION_TOKENS,
    EASING_TOKENS, STAGGER_TOKENS,
};

pub fn compile_motion_react(doc: &DesignDocument) -> Vec<ExportedFile> {
    let mut tokens_ts = String::from("// Deterministic Motion Tokens for motion/react\n\n");
    tokens_ts.push_str("export const motionDurations = {\n");
    for (k, ms) in DURATION_TOKENS {
        let name = k.trim_start_matches("$duration.");
        tokens_ts.push_str(&format!("  {name}: {:.3},\n", (*ms as f32) / 1000.0));
    }
    tokens_ts.push_str("} as const;\n\nexport const motionEasings = {\n");
    for e in EASING_TOKENS {
        let name = e.key.trim_start_matches("$easing.").replace('.', "_");
        match e.kind {
            EasingKind::CubicBezier => {
                tokens_ts.push_str(&format!(
                    "  {name}: [{}, {}, {}, {}] as const,\n",
                    e.cubic[0], e.cubic[1], e.cubic[2], e.cubic[3]
                ));
            }
            EasingKind::Spring => {
                tokens_ts.push_str(&format!(
                    "  {name}: {{ type: \"spring\" as const, stiffness: {}, damping: {}, mass: {} }},\n",
                    e.stiffness, e.damping, e.mass
                ));
            }
        }
    }
    tokens_ts.push_str("} as const;\n\nexport const motionStaggers = {\n");
    for (k, ms) in STAGGER_TOKENS {
        let name = k.trim_start_matches("$stagger.");
        tokens_ts.push_str(&format!("  {name}: {:.3},\n", (*ms as f32) / 1000.0));
    }
    tokens_ts.push_str("} as const;\n");

    let mut page_ts = String::from(
        "import React from \"react\";\nimport { motion, useReducedMotion } from \"motion/react\";\nimport { motionDurations, motionEasings, motionStaggers } from \"../motion/motionTokens\";\n\n",
    );

    // Emit choreography variants
    for track in &doc.motion.choreography_tracks {
        let stagger_sec = track
            .stagger_token
            .as_deref()
            .and_then(resolve_stagger_token)
            .unwrap_or(60) as f32
            / 1000.0;
        let stagger_prop = match track.mode {
            ChoreographyMode::Stagger => format!("staggerChildren: {stagger_sec:.3}"),
            ChoreographyMode::Sequence => "staggerChildren: 0.12".to_string(),
            ChoreographyMode::Parallel => "staggerChildren: 0".to_string(),
        };
        page_ts.push_str(&format!(
            "export const {}Variants = {{\n  hidden: {{ opacity: 0 }},\n  visible: {{\n    opacity: 1,\n    transition: {{ {stagger_prop} }},\n  }},\n}};\n\n",
            track.id
        ));
    }

    page_ts.push_str("export const MotionInteractiveLayer: React.FC = () => {\n");
    page_ts.push_str("  const prefersReduced = useReducedMotion();\n");
    page_ts.push_str("  const safeMotion = (vals: Record<string, unknown>) => prefersReduced ? { opacity: 1 } : vals;\n");
    page_ts.push_str("  return (\n    <motion.div initial=\"hidden\" animate=\"visible\" className=\"flex flex-col gap-4\">\n");

    for (id, node) in &doc.nodes {
        let shared = node
            .shared_id
            .as_deref()
            .map(|s| format!(" layoutId=\"{s}\""))
            .unwrap_or_default();

        if let Some(inter) = &node.interaction {
            let hover_json = inter
                .states
                .get(&InteractionState::Hover)
                .map(|h| {
                    format!(
                        "{{ scale: {}, y: {} }}",
                        h.scale.unwrap_or(1.0),
                        h.translate_y.unwrap_or(0.0)
                    )
                })
                .unwrap_or_else(|| "{}".to_string());
            let press_json = inter
                .states
                .get(&InteractionState::Press)
                .map(|p| {
                    format!(
                        "{{ scale: {}, y: {} }}",
                        p.scale.unwrap_or(1.0),
                        p.translate_y.unwrap_or(0.0)
                    )
                })
                .unwrap_or_else(|| "{}".to_string());
            let dur_s = resolve_duration_token(&inter.transition.duration_token).unwrap_or(180) as f32 / 1000.0;
            let ease_comment = resolve_easing_token(&inter.transition.easing_token)
                .map(|e| e.key)
                .unwrap_or("$easing.standard");
            page_ts.push_str(&format!(
                "      <motion.div key=\"{id}\"{shared} whileHover={{safeMotion({hover_json})}} whileTap={{safeMotion({press_json})}} transition={{{{ duration: {dur_s:.3} /* {ease_comment} */ }}}}>\n        <span>{}</span>\n      </motion.div>\n",
                node.name
            ));
        } else if let NodeKind::Vector { asset_key, .. } = &node.kind {
            if let Some(rig) = resolve_vector_rig(asset_key) {
                page_ts.push_str(&format!(
                    "      <svg width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" data-rig=\"{asset_key}\">\n"
                ));
                for part in rig.parts {
                    // Always emit transformBox: "view-box" per Section 8 to prevent pivot drift
                    page_ts.push_str(&format!(
                        "        <motion.path d=\"{}\" fill=\"{}\" stroke=\"currentColor\" strokeWidth=\"{}\" style={{{{ transformBox: \"view-box\", transformOrigin: \"{}% {}%\" }}}} />\n",
                        part.path_d,
                        if part.filled { "currentColor" } else { "none" },
                        part.stroke_width,
                        (part.pivot[0] * 100.0) as u32,
                        (part.pivot[1] * 100.0) as u32,
                    ));
                }
                page_ts.push_str("      </svg>\n");
            }
        }
    }

    page_ts.push_str("    </motion.div>\n  );\n};\n");

    let _ = (&doc.motion.vector_animations,);
    vec![
        ExportedFile {
            path: "motion/motionTokens.ts".to_string(),
            language: "ts".to_string(),
            content: tokens_ts,
        },
        ExportedFile {
            path: "pages/MotionInteractiveLayer.tsx".to_string(),
            language: "tsx".to_string(),
            content: page_ts,
        },
    ]
}
