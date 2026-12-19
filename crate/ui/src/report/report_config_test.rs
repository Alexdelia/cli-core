use super::{DEFAULT_DETAIL_BLOCK_LIMIT, DEFAULT_DETAIL_LINE_LIMIT, ReportConfig};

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
fn all_lifts_detail_caps() {
	let config = ReportConfig {
		all: true,
		..ReportConfig::default()
	};
	assert_eq!(config.detail_block_cap(), None);
	assert_eq!(config.detail_line_cap(), None);
}

#[test]
fn flags_and_limit_are_independent() {
	let config = ReportConfig {
		all: true,
		detail_block_limit: 32,
		detail_line_limit: 20,
		diagnostic_limit: 7,
		verbose: false,
	};
	assert!(config.all);
	assert!(!config.verbose);
	assert_eq!(config.diagnostic_limit, 7);
	let verbose = ReportConfig {
		all: false,
		detail_block_limit: 32,
		detail_line_limit: 20,
		diagnostic_limit: 1,
		verbose: true,
	};
	assert!(!verbose.all);
	assert!(verbose.verbose);
	assert_eq!(verbose.diagnostic_limit, 1);
}
