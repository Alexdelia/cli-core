use std::time::Duration;

use crate::event::{Event, Record};
use crate::label;
use crate::report::{ReportDetailBlock, ReportOutcome, ReportProgress};
use crate::resource;
use crate::test_support::report;
use crate::test_support::report_append::{applied, config, texts};
use crate::test_support::script;

fn global_pointer() -> Record {
	script::at(
		None,
		Event::ReportLogPointer {
			path: "/run/run.log".to_owned(),
		},
	)
}

fn progress() -> ReportProgress {
	ReportProgress {
		active_row_list: Vec::new(),
		elapsed: Duration::ZERO,
		eta: None,
		failed: 0,
		finished: 0,
		rate: None,
		total: 1,
		wait_row_list: Vec::new(),
	}
}

#[test]
fn notices_and_pointer_without_a_known_row_are_global() {
	let record_list = [
		report::row_warn(7, "slow"),
		report::row_error(7, "bad"),
		report::row_info(7, vec![resource::label(label!("detail"))]),
		global_pointer(),
	];
	assert_eq!(
		texts(&applied(&record_list, config(false, true))),
		[
			"warning: slow",
			"error: bad",
			"info: detail",
			"log: /run/run.log"
		]
	);
}

#[test]
fn row_events_without_a_known_row_print_nothing() {
	let block = ReportDetailBlock::new(resource::label(label!("patient")), None, Vec::new());
	let record_list = [
		report::row_detail(7, block),
		report::row_progress(7, progress()),
		report::row_finished(7, ReportOutcome::Failed, 5),
	];
	assert_eq!(applied(&record_list, config(true, true)), []);
}
