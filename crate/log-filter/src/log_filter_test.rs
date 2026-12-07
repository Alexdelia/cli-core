use tracing::Level;
use tracing::level_filters::LevelFilter;
use ui::{Notice, prose, resource};

use super::LogFilter;

const VARIABLE: &str = "DEMO_LOG";

fn parse(value: Option<&str>) -> LogFilter {
	LogFilter::parse(VARIABLE, value)
}

#[test]
fn unset_filter_is_debug_without_warning() {
	let filter = parse(None);
	assert_eq!(
		filter.target_filter().default_level(),
		Some(LevelFilter::DEBUG)
	);
	assert!(filter.warning().is_none());
}

#[test]
fn default_filter_is_debug() {
	assert_eq!(
		LogFilter::default().target_filter().default_level(),
		Some(LevelFilter::DEBUG)
	);
}

#[test]
fn valid_filter_keeps_its_target_set() {
	let filter = parse(Some("alpha=trace,beta=info"));
	let target_filter = filter.target_filter();
	assert!(target_filter.would_enable("alpha::inner", &Level::TRACE));
	assert!(!target_filter.would_enable("beta::inner", &Level::DEBUG));
	assert!(filter.warning().is_none());
}

#[test]
fn invalid_filter_warns_and_falls_back_to_debug() {
	let filter = parse(Some("alpha=loud"));
	assert_eq!(
		filter.target_filter().default_level(),
		Some(LevelFilter::DEBUG)
	);
	assert!(filter.warning().is_some());
}

#[test]
fn invalid_filter_warning_names_the_app_variable() {
	let warning = parse(Some("alpha=loud")).warning();
	assert_eq!(
		warning,
		Some(Notice::from(prose!(
			"{} is not a log filter, {} applies",
			resource::env(VARIABLE, "alpha=loud"),
			resource::env(VARIABLE, "debug")
		)))
	);
	assert_ne!(
		warning,
		LogFilter::parse("OTHER_LOG", Some("alpha=loud")).warning()
	);
}
