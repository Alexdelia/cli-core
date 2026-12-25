use super::{ReportOutcome, ReportShown};

const OUTCOME_LIST: [ReportOutcome; 4] = [
	ReportOutcome::Cached,
	ReportOutcome::Failed,
	ReportOutcome::Passed,
	ReportOutcome::Skipped,
];

fn shown_list(shown: ReportShown) -> Vec<ReportOutcome> {
	OUTCOME_LIST
		.into_iter()
		.filter(|&outcome| shown.shows(outcome))
		.collect()
}

#[test]
fn every_outcome_is_shown_by_default() {
	assert_eq!(shown_list(ReportShown::default()), OUTCOME_LIST);
}

#[test]
fn executed_hides_cached_and_skipped() {
	assert_eq!(
		shown_list(ReportShown::Executed),
		[ReportOutcome::Failed, ReportOutcome::Passed]
	);
}

#[test]
fn failed_shows_only_failed() {
	assert_eq!(shown_list(ReportShown::Failed), [ReportOutcome::Failed]);
}
