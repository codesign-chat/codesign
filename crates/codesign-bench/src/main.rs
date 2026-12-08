use codesign_bench::run_full_benchmark;

fn main() {
    let report = run_full_benchmark();
    let g = &report.gates;
    println!("=== Codesign Automated Benchmark Suite ({} Cases x {} Runs = {} Runs) ===", report.total_cases, report.runs_per_case, report.total_runs);
    println!("1. Schema First-Pass Valid : {:5.1}% (gate >= 95.0%) -> {}", g.schema_first_pass_rate * 100.0, if g.schema_gate_passed { "PASS" } else { "FAIL" });
    println!("2. Linter Zero-Error Init  : {:5.1}% (gate >= 75.0%) -> {}", g.initial_lint_zero_rate * 100.0, if g.initial_lint_gate_passed { "PASS" } else { "FAIL" });
    println!("   Linter Zero-Error Final : {:5.1}% (gate >= 95.0%) -> {}", g.final_lint_zero_rate * 100.0, if g.final_lint_gate_passed { "PASS" } else { "FAIL" });
    println!("3. Requirement AST Coverage: {:5.1}% (gate >= 95.0%) -> {}", g.ast_coverage_rate * 100.0, if g.ast_gate_passed { "PASS" } else { "FAIL" });
    println!("4. Visual 5-Dim Mean Score : {:5.2} / 5.00 (gate >= 4.20) -> {}", g.visual_mean_score, if g.visual_gate_passed { "PASS" } else { "FAIL" });
    println!("5. Lock Violation Rate     : {:5.1}% (gate ==  0.0%) -> {}", g.lock_violation_rate * 100.0, if g.lock_gate_passed { "PASS" } else { "FAIL" });
    println!("   Pass^3 Stability Rate   : {:5.1}% (gate >= 85.0%) -> {}", g.pass_cubed_rate * 100.0, if g.pass_cubed_gate_passed { "PASS" } else { "FAIL" });
    println!("--- Overall MVP Gate: {} ---", if g.all_gates_passed { "PASS" } else { "FAIL" });

    for c in &report.cases {
        println!(
            "  [{:4}] {:38} | init0={} final0={} ast={:.0}% vlm={:.2}",
            if c.pass_cubed { "PASS" } else { "FAIL" },
            c.id,
            c.runs.iter().filter(|r| r.initial_lint_zero).count(),
            c.runs.iter().filter(|r| r.final_lint_zero).count(),
            c.runs[0].ast_coverage * 100.0,
            c.runs[0].visual_score,
        );
    }

    if !g.all_gates_passed {
        std::process::exit(1);
    }
}
