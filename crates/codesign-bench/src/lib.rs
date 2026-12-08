pub mod cases;
pub mod runner;

pub use cases::*;
pub use runner::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_20_page_60_run_mvp_release_gates_pass() {
        let report = run_full_benchmark();
        assert_eq!(report.total_cases, 20);
        assert_eq!(report.total_runs, 60);
        assert!(
            report.gates.all_gates_passed,
            "Benchmark MVP gates failed: {:#?}",
            report.gates
        );
    }
}
