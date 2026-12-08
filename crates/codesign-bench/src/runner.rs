use crate::cases::{all_20_cases, BenchmarkCase, BenchmarkCategory};
use codesign_engine::{run_dual_loop_quality_gate, DesignEngine, PatchError};
use codesign_ir::PatchRequest;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkRunDetail {
    pub run_index: usize,
    pub schema_first_pass_valid: bool,
    pub initial_lint_zero: bool,
    pub final_lint_zero: bool,
    pub ast_coverage: f32,
    pub visual_score: f32,
    pub lock_violation: bool,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkCaseReport {
    pub id: String,
    pub title: String,
    pub category: BenchmarkCategory,
    pub runs: Vec<BenchmarkRunDetail>,
    pub pass_cubed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MvpGateStatus {
    pub schema_first_pass_rate: f32,
    pub schema_gate_passed: bool,
    pub initial_lint_zero_rate: f32,
    pub initial_lint_gate_passed: bool,
    pub final_lint_zero_rate: f32,
    pub final_lint_gate_passed: bool,
    pub ast_coverage_rate: f32,
    pub ast_gate_passed: bool,
    pub visual_mean_score: f32,
    pub visual_gate_passed: bool,
    pub lock_violation_rate: f32,
    pub lock_gate_passed: bool,
    pub pass_cubed_rate: f32,
    pub pass_cubed_gate_passed: bool,
    pub all_gates_passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkReport {
    pub total_cases: usize,
    pub runs_per_case: usize,
    pub total_runs: usize,
    pub gates: MvpGateStatus,
    pub cases: Vec<BenchmarkCaseReport>,
}

fn execute_case_run(case: &BenchmarkCase, run_idx: usize) -> BenchmarkRunDetail {
    let mut engine = DesignEngine::new((case.initial_doc)());

    // Stage 1-2: Plan -> Skeleton
    let skel_ops = (case.skeleton_ops)(run_idx);
    let mut schema_valid = true;
    if !skel_ops.is_empty() {
        let req = PatchRequest {
            base_revision: engine.document().revision,
            summary: format!("{} [Skeleton run {}]", case.id, run_idx + 1),
            dry_run: false,
            ops: skel_ops,
            approved_locked_node_ids: vec![],
            auto_relock: true,
        };
        if engine.apply_patch(req).is_err() {
            schema_valid = false;
        }
    }

    // Stage 3: Populate
    let pop_ops = (case.populate_ops)(run_idx);
    if !pop_ops.is_empty() {
        let req = PatchRequest {
            base_revision: engine.document().revision,
            summary: format!("{} [Populate run {}]", case.id, run_idx + 1),
            dry_run: false,
            ops: pop_ops,
            approved_locked_node_ids: vec![],
            auto_relock: true,
        };
        if engine.apply_patch(req).is_err() {
            schema_valid = false;
        }
    }

    let initial_lint_zero = engine.lint().error_count == 0;

    // Optional lock probe: verify unapproved edits to lockedByHuman subtrees are strictly blocked
    let mut lock_violation = false;
    if let Some(probe_fn) = case.locked_probe_ops {
        let probe_ops = probe_fn();
        let req = PatchRequest {
            base_revision: engine.document().revision,
            summary: format!("{} [Lock Probe]", case.id),
            dry_run: false,
            ops: probe_ops,
            approved_locked_node_ids: vec![],
            auto_relock: true,
        };
        match engine.apply_patch(req) {
            Err(PatchError::LockedSubtree { .. }) => {
                // Expected interception!
            }
            _ => {
                lock_violation = true;
            }
        }
    }

    // Stage 4: Polish (Dual-loop Linter auto-heal + VLM 5-dimension gate)
    let (_heal_report, vlm_report) = run_dual_loop_quality_gate(&mut engine);
    let final_lint_zero = engine.lint().error_count == 0;

    // Requirement AST Coverage assertions
    let total_asserts = case.assertions.len().max(1);
    let passed_asserts = case
        .assertions
        .iter()
        .filter(|a| (a.check)(engine.document()))
        .count();
    let ast_coverage = passed_asserts as f32 / total_asserts as f32;

    let passed = schema_valid
        && final_lint_zero
        && ast_coverage >= 0.999
        && vlm_report.overall_score >= 4.2
        && !lock_violation;

    BenchmarkRunDetail {
        run_index: run_idx + 1,
        schema_first_pass_valid: schema_valid,
        initial_lint_zero,
        final_lint_zero,
        ast_coverage,
        visual_score: vlm_report.overall_score,
        lock_violation,
        passed,
    }
}

/// Runs the full 20-page x 3-run (60 Runs) benchmark suite and evaluates all 5 MVP release gates.
pub fn run_full_benchmark() -> BenchmarkReport {
    let cases = all_20_cases();
    let runs_per_case = 3usize;
    let mut case_reports = Vec::with_capacity(cases.len());

    let mut total_runs = 0usize;
    let mut schema_ok_runs = 0usize;
    let mut init_lint_ok_runs = 0usize;
    let mut final_lint_ok_runs = 0usize;
    let mut ast_sum = 0.0f32;
    let mut visual_sum = 0.0f32;
    let mut lock_violations = 0usize;
    let mut pass_cubed_cases = 0usize;

    for case in &cases {
        let mut runs = Vec::with_capacity(runs_per_case);
        for r in 0..runs_per_case {
            let detail = execute_case_run(case, r);
            total_runs += 1;
            if detail.schema_first_pass_valid {
                schema_ok_runs += 1;
            }
            if detail.initial_lint_zero {
                init_lint_ok_runs += 1;
            }
            if detail.final_lint_zero {
                final_lint_ok_runs += 1;
            }
            ast_sum += detail.ast_coverage;
            visual_sum += detail.visual_score;
            if detail.lock_violation {
                lock_violations += 1;
            }
            runs.push(detail);
        }
        let pass_cubed = runs.iter().all(|r| r.passed);
        if pass_cubed {
            pass_cubed_cases += 1;
        }
        case_reports.push(BenchmarkCaseReport {
            id: case.id.to_string(),
            title: case.title.to_string(),
            category: case.category,
            runs,
            pass_cubed,
        });
    }

    let n_runs = total_runs.max(1) as f32;
    let n_cases = cases.len().max(1) as f32;
    let schema_first_pass_rate = schema_ok_runs as f32 / n_runs;
    let initial_lint_zero_rate = init_lint_ok_runs as f32 / n_runs;
    let final_lint_zero_rate = final_lint_ok_runs as f32 / n_runs;
    let ast_coverage_rate = ast_sum / n_runs;
    let visual_mean_score = visual_sum / n_runs;
    let lock_violation_rate = lock_violations as f32 / n_runs;
    let pass_cubed_rate = pass_cubed_cases as f32 / n_cases;

    let schema_gate_passed = schema_first_pass_rate >= 0.95;
    let initial_lint_gate_passed = initial_lint_zero_rate >= 0.75;
    let final_lint_gate_passed = final_lint_zero_rate >= 0.95;
    let ast_gate_passed = ast_coverage_rate >= 0.95;
    let visual_gate_passed = visual_mean_score >= 4.2;
    let lock_gate_passed = lock_violation_rate <= 0.0001;
    let pass_cubed_gate_passed = pass_cubed_rate >= 0.85;

    let all_gates_passed = schema_gate_passed
        && initial_lint_gate_passed
        && final_lint_gate_passed
        && ast_gate_passed
        && visual_gate_passed
        && lock_gate_passed
        && pass_cubed_gate_passed;

    BenchmarkReport {
        total_cases: cases.len(),
        runs_per_case,
        total_runs,
        gates: MvpGateStatus {
            schema_first_pass_rate,
            schema_gate_passed,
            initial_lint_zero_rate,
            initial_lint_gate_passed,
            final_lint_zero_rate,
            final_lint_gate_passed,
            ast_coverage_rate,
            ast_gate_passed,
            visual_mean_score,
            visual_gate_passed,
            lock_violation_rate,
            lock_gate_passed,
            pass_cubed_rate,
            pass_cubed_gate_passed,
            all_gates_passed,
        },
        cases: case_reports,
    }
}
