#![cfg(feature = "report")]

use crate::event::Record;
use crate::projection::{ReportAppend, Sink};
use crate::report::ReportConfig;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::solo::Solo;

pub(crate) fn config(all: bool, verbose: bool) -> ReportConfig {
	ReportConfig {
		all,
		detail_block_limit: 32,
		detail_line_limit: 20,
		diagnostic_limit: 32,
		verbose,
	}
}

pub(crate) fn applied(record_list: &[Record], config: ReportConfig) -> Vec<(Sink, String)> {
	let mut solo = Solo::new(ReportAppend::new(PLAIN, false, config));
	record_list
		.iter()
		.flat_map(|record| solo.apply(record).0)
		.collect()
}

pub(crate) fn texts(entry_list: &[(Sink, String)]) -> Vec<String> {
	entry_list
		.iter()
		.map(|entry| entry.1.trim_end().to_owned())
		.collect()
}
