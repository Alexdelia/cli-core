use super::diagnostic_budget::DiagnosticBudget;
use crate::report::ReportConfig;

fn limited(run_diagnostic_limit: Option<usize>) -> ReportConfig {
	ReportConfig {
		run_diagnostic_limit,
		..ReportConfig::default()
	}
}

#[test]
fn no_run_limit_never_narrows() {
	let config = limited(None);
	let mut budget = DiagnosticBudget::new(config);
	budget.spend(1000);
	assert!(!budget.is_used_up());
	assert_eq!(budget.narrowed(config), config);
}

#[test]
fn spending_narrows_both_row_limits_until_used_up() {
	let config = limited(Some(5));
	let mut budget = DiagnosticBudget::new(config);
	assert_eq!(budget.narrowed(config).diagnostic_limit, 5);
	budget.spend(3);
	assert_eq!(budget.narrowed(config).diagnostic_limit, 2);
	assert_eq!(budget.narrowed(config).detail_block_limit, 2);
	assert!(!budget.is_used_up());
	budget.spend(4);
	assert!(budget.is_used_up());
	assert_eq!(budget.narrowed(config).detail_block_limit, 0);
}

#[test]
fn row_limit_below_the_budget_is_kept() {
	let config = ReportConfig {
		diagnostic_limit: 2,
		..limited(Some(5))
	};
	let budget = DiagnosticBudget::new(config);
	assert_eq!(budget.narrowed(config).diagnostic_limit, 2);
	assert_eq!(budget.narrowed(config).detail_block_limit, 5);
}

#[test]
fn all_lifts_the_run_limit() {
	let config = ReportConfig {
		all: true,
		..limited(Some(0))
	};
	assert!(!DiagnosticBudget::new(config).is_used_up());
}
