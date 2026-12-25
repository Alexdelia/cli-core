use std::time::Duration;

use super::{
	DEFAULT_DETAIL_BLOCK_LIMIT, DEFAULT_DETAIL_LINE_LIMIT, ReportConfig, ReportHeartbeat,
	ReportShown, ReportStream, ReportTally,
};

#[test]
fn default_config_is_human_report_with_cap_32() {
	let config = ReportConfig::default();
	assert!(!config.all);
	assert!(!config.verbose);
	assert_eq!(config.diagnostic_limit, 32);
	assert_eq!(config.detail_block_limit, DEFAULT_DETAIL_BLOCK_LIMIT);
	assert_eq!(config.detail_line_limit, DEFAULT_DETAIL_LINE_LIMIT);
	assert_eq!(config.detail_block_limit, 32);
	assert_eq!(config.detail_line_limit, 20);
	assert_eq!(config.detail_block_cap(), Some(32));
	assert_eq!(config.detail_line_cap(), Some(20));
}

#[test]
fn default_shape_is_neutral() {
	let config = ReportConfig::default();
	assert_eq!(config.failed_label_limit, 0);
	assert_eq!(config.heartbeat, None);
	assert_eq!(config.run_diagnostic_limit, None);
	assert_eq!(config.run_diagnostic_cap(), None);
	assert_eq!(config.shown, ReportShown::default());
	assert_eq!(config.stream, ReportStream::default());
	assert_eq!(config.tally, ReportTally::default());
	assert_eq!(config.shown, ReportShown::Every);
	assert_eq!(config.stream, ReportStream::Split);
	assert_eq!(config.tally, ReportTally::Executed);
}

#[test]
fn all_lifts_detail_and_run_caps() {
	let capped = ReportConfig {
		run_diagnostic_limit: Some(3),
		..ReportConfig::default()
	};
	assert_eq!(capped.run_diagnostic_cap(), Some(3));
	let config = ReportConfig {
		all: true,
		..capped
	};
	assert_eq!(config.detail_block_cap(), None);
	assert_eq!(config.detail_line_cap(), None);
	assert_eq!(config.run_diagnostic_cap(), None);
}

#[test]
fn flags_and_limit_are_independent() {
	let config = ReportConfig {
		all: true,
		diagnostic_limit: 7,
		..ReportConfig::default()
	};
	assert!(config.all);
	assert!(!config.verbose);
	assert_eq!(config.diagnostic_limit, 7);
	let verbose = ReportConfig {
		diagnostic_limit: 1,
		verbose: true,
		..ReportConfig::default()
	};
	assert!(!verbose.all);
	assert!(verbose.verbose);
	assert_eq!(verbose.diagnostic_limit, 1);
}

#[test]
fn complete_config_shows_everything_and_keeps_verbose_and_tally() {
	let config = ReportConfig {
		failed_label_limit: 5,
		heartbeat: Some(ReportHeartbeat {
			after: Duration::from_secs(20),
			every: Duration::from_mins(1),
		}),
		run_diagnostic_limit: Some(1),
		shown: ReportShown::Failed,
		tally: ReportTally::Every,
		..ReportConfig::default()
	};
	assert_eq!(
		config.complete(),
		ReportConfig {
			all: true,
			heartbeat: None,
			run_diagnostic_limit: None,
			shown: ReportShown::Every,
			..config
		}
	);
	assert!(!config.complete().verbose);
}
