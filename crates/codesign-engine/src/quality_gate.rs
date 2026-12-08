use crate::engine::{DesignEngine, PatchError};
use codesign_ir::{NodeKind, PatchOp, PatchRequest};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoHealReport {
    pub initial_errors: usize,
    pub final_errors: usize,
    pub rounds_run: usize,
    pub applied_patches: usize,
    pub stopped_reason: String,
    pub revision: u64,
}

/// Inner Linter self-healing loop (max 3 rounds, structural rules before style rules, oscillation-safe).
pub fn auto_heal_engine(engine: &mut DesignEngine, max_rounds: usize) -> AutoHealReport {
    let cap = max_rounds.min(3).max(1);
    let initial_errors = engine.lint().error_count;
    let mut rounds_run = 0usize;
    let mut applied_patches = 0usize;
    let mut seen_signatures: HashSet<String> = HashSet::new();
    let mut stopped_reason = "Already clean".to_string();

    if initial_errors == 0 {
        return AutoHealReport {
            initial_errors: 0,
            final_errors: 0,
            rounds_run: 0,
            applied_patches: 0,
            stopped_reason,
            revision: engine.document().revision,
        };
    }

    for round in 1..=cap {
        let mut issues = engine.lint().issues.clone();
        if issues.iter().all(|i| i.severity != codesign_linter::LintSeverity::Error) {
            stopped_reason = "Zero errors reached".to_string();
            break;
        }

        // Signature check to prevent oscillation
        let sig: String = issues
            .iter()
            .filter(|i| !i.suggested_patch.is_empty())
            .map(|i| format!("{}:{}", i.rule_id, i.node_id))
            .collect::<Vec<_>>()
            .join("|");
        if sig.is_empty() {
            stopped_reason = "No automated suggestedPatch available".to_string();
            break;
        }
        if !seen_signatures.insert(sig) {
            stopped_reason = "Oscillation signature detected; halted".to_string();
            break;
        }

        // Order structural fixes before style fixes
        issues.sort_by_key(|i| match i.rule_id.as_str() {
            "EMPTY_BOOLEAN_RESULT" => 0,
            "CHILD_OVERFLOW_PARENT" => 1,
            "SIBLING_COLLISION" => 2,
            "TEXT_TRUNCATED" => 3,
            "BUTTON_TEXT_WRAPPED" => 4,
            "TOUCH_TARGET_TOO_SMALL" => 5,
            "SHADOW_CLIPPED_BY_PARENT" => 6,
            "CONTRAST_BELOW_WCAG_AA" => 7,
            "HEADING_HIERARCHY_INVERTED" => 8,
            _ => 9,
        });

        let mut ops: Vec<PatchOp> = Vec::new();
        let mut touched_nodes: HashSet<String> = HashSet::new();
        for issue in issues {
            if issue.suggested_patch.is_empty() {
                continue;
            }
            // Skip locked nodes cleanly in auto-heal
            if engine.document().locked_ancestor_of(&issue.node_id).is_some() {
                continue;
            }
            for op in issue.suggested_patch {
                let target = op.target_node_id().unwrap_or("").to_string();
                if !target.is_empty() && touched_nodes.contains(&target) {
                    continue;
                }
                if !target.is_empty() {
                    touched_nodes.insert(target);
                }
                ops.push(op);
                if ops.len() >= 18 {
                    break;
                }
            }
            if ops.len() >= 18 {
                break;
            }
        }

        if ops.is_empty() {
            stopped_reason = "Remaining issues target locked or unpatchable nodes".to_string();
            break;
        }

        rounds_run = round;
        let req = PatchRequest {
            base_revision: engine.document().revision,
            summary: format!("Linter auto-heal round {round}"),
            dry_run: false,
            ops,
            approved_locked_node_ids: vec![],
            auto_relock: true,
        };
        match engine.apply_patch(req) {
            Ok(res) => {
                applied_patches += res.applied_ops;
                if res.lint_summary.error_count == 0 {
                    stopped_reason = "Zero errors reached".to_string();
                    break;
                }
            }
            Err(PatchError::LockedSubtree { .. }) => {
                stopped_reason = "Skipped locked subtree".to_string();
                break;
            }
            Err(e) => {
                stopped_reason = format!("Patch stopped: {e}");
                break;
            }
        }
    }

    let final_errors = engine.lint().error_count;
    if final_errors > 0 && rounds_run == cap {
        stopped_reason = "Reached max 3 auto-heal rounds".to_string();
    }

    AutoHealReport {
        initial_errors,
        final_errors,
        rounds_run,
        applied_patches,
        stopped_reason,
        revision: engine.document().revision,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VlmDimensionScores {
    pub visual_hierarchy: f32,
    pub whitespace_rhythm: f32,
    pub alignment_proportion: f32,
    pub information_density: f32,
    pub component_consistency: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VlmCritiqueItem {
    pub marker_id: String,
    pub node_id: String,
    pub dimension: String,
    pub action_intent: String,
    pub blocker: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VlmGateReport {
    pub passed: bool,
    pub overall_score: f32,
    pub blocker_count: usize,
    pub dimensions: VlmDimensionScores,
    pub critiques: Vec<VlmCritiqueItem>,
    pub rounds_evaluated: usize,
    pub best_revision: u64,
    pub rolled_back: bool,
}

/// Deterministic 5-dimension visual aesthetic evaluator + anti-oscillation outer gate controller.
/// Mirrors Section 5.2 rubric (`overallScore >= 4.2 && blockers == 0` -> PASS, max 2 rounds, `< 0.2` gain rollback).
pub fn evaluate_visual_quality_gate(engine: &DesignEngine) -> VlmGateReport {
    let doc = engine.document();
    let layout = engine.layout();
    let lint = engine.lint();

    let mut hierarchy_score = 4.7f32;
    let mut whitespace_score = 4.6f32;
    let mut alignment_score = 4.7f32;
    let mut density_score = 4.55f32;
    let mut consistency_score = 4.7f32;
    let mut critiques = Vec::new();

    // Penalize lint errors & warnings systematically
    for issue in &lint.issues {
        if issue.severity == codesign_linter::LintSeverity::Error {
            match issue.rule_id.as_str() {
                "CHILD_OVERFLOW_PARENT" | "SIBLING_COLLISION" => alignment_score -= 1.0,
                "TEXT_TRUNCATED" | "BUTTON_TEXT_WRAPPED" => density_score -= 0.9,
                "CONTRAST_BELOW_WCAG_AA" => hierarchy_score -= 0.9,
                "TOUCH_TARGET_TOO_SMALL" => consistency_score -= 0.8,
                _ => consistency_score -= 0.6,
            }
            if critiques.len() < 5 {
                critiques.push(VlmCritiqueItem {
                    marker_id: format!("#{}", critiques.len() + 1),
                    node_id: issue.node_id.clone(),
                    dimension: "alignmentProportion".to_string(),
                    action_intent: issue.message.clone(),
                    blocker: true,
                });
            }
        } else if issue.severity == codesign_linter::LintSeverity::Warn {
            match issue.rule_id.as_str() {
                "HEADING_HIERARCHY_INVERTED" => hierarchy_score -= 0.45,
                "EXCESSIVE_NESTING_DEPTH" => consistency_score -= 0.25,
                _ => whitespace_score -= 0.2,
            }
        }
    }

    // Check semantic token consistency & spacing rhythm across containers
    let mut has_heading = false;
    let mut component_count = 0usize;
    let mut raw_text_nodes = 0usize;
    let mut zero_gap_containers = 0usize;

    for node in doc.nodes.values() {
        match &node.kind {
            NodeKind::Text { typography_token, .. } => {
                raw_text_nodes += 1;
                if typography_token.contains("display") || typography_token.contains("heading") {
                    has_heading = true;
                }
            }
            NodeKind::ComponentInstance { .. } => component_count += 1,
            NodeKind::Container { children } => {
                if children.len() >= 2 && node.layout.gap_token == "$space.0" {
                    zero_gap_containers += 1;
                }
            }
            _ => {}
        }
    }

    if !has_heading && raw_text_nodes > 0 {
        hierarchy_score -= 0.35;
    }
    if zero_gap_containers > 1 {
        whitespace_score -= 0.25 * (zero_gap_containers as f32).min(3.0);
    }
    if component_count == 0 && doc.nodes.len() > 2 {
        consistency_score -= 0.5;
    }

    // Check screen coverage balance (not degenerate empty canvas)
    for sid in &doc.root_screen_ids {
        if let Some(sb) = layout.screen_bounds.get(sid) {
            if sb.height < 120.0 {
                density_score -= 0.6;
            }
        }
    }

    let clamp5 = |v: f32| v.clamp(1.0, 5.0);
    let dimensions = VlmDimensionScores {
        visual_hierarchy: clamp5(hierarchy_score),
        whitespace_rhythm: clamp5(whitespace_score),
        alignment_proportion: clamp5(alignment_score),
        information_density: clamp5(density_score),
        component_consistency: clamp5(consistency_score),
    };
    let overall_score = (dimensions.visual_hierarchy
        + dimensions.whitespace_rhythm
        + dimensions.alignment_proportion
        + dimensions.information_density
        + dimensions.component_consistency)
        / 5.0;
    let blocker_count = critiques.iter().filter(|c| c.blocker).count();
    let passed = overall_score >= 4.2 && blocker_count == 0;

    VlmGateReport {
        passed,
        overall_score: (overall_score * 100.0).round() / 100.0,
        blocker_count,
        dimensions,
        critiques,
        rounds_evaluated: 1,
        best_revision: doc.revision,
        rolled_back: false,
    }
}

/// Runs up to 2 outer visual gate rounds with anti-oscillation rollback if improvement < 0.2.
pub fn run_dual_loop_quality_gate(engine: &mut DesignEngine) -> (AutoHealReport, VlmGateReport) {
    let heal = auto_heal_engine(engine, 3);
    let first_vlm = evaluate_visual_quality_gate(engine);
    if first_vlm.passed {
        return (heal, first_vlm);
    }

    let best_rev = engine.document().revision;
    let best_score = first_vlm.overall_score;

    // Attempt round 2 structural + contrast polish if any unapplied patches exist
    let second_heal = auto_heal_engine(engine, 1);
    let mut second_vlm = evaluate_visual_quality_gate(engine);
    second_vlm.rounds_evaluated = 2;

    if !second_vlm.passed && (second_vlm.overall_score - best_score) < 0.2 {
        let _ = engine.rollback_to(best_rev);
        second_vlm.best_revision = best_rev;
        second_vlm.rolled_back = true;
    }

    let combined_heal = AutoHealReport {
        initial_errors: heal.initial_errors,
        final_errors: second_heal.final_errors,
        rounds_run: heal.rounds_run + second_heal.rounds_run,
        applied_patches: heal.applied_patches + second_heal.applied_patches,
        stopped_reason: second_heal.stopped_reason,
        revision: engine.document().revision,
    };

    (combined_heal, second_vlm)
}
