use super::ReportConfig;

#[test]
fn default_config_is_human_report_with_cap_32() {
	let config = ReportConfig::default();
	assert!(!config.all);
	assert!(!config.verbose);
	assert_eq!(config.diagnostic_limit, 32);
}

#[test]
fn flags_and_limit_are_independent() {
	let config = ReportConfig {
		all: true,
		diagnostic_limit: 7,
		verbose: false,
	};
	assert!(config.all);
	assert!(!config.verbose);
	assert_eq!(config.diagnostic_limit, 7);
	let verbose = ReportConfig {
		all: false,
		diagnostic_limit: 1,
		verbose: true,
	};
	assert!(!verbose.all);
	assert!(verbose.verbose);
	assert_eq!(verbose.diagnostic_limit, 1);
}
