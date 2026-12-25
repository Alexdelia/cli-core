use crate::event::{Record, TaskOutcome};
use crate::report::{ReportConfig, ReportOutcome, ReportShown, ReportTally};
use crate::test_support::report;
use crate::test_support::report_append::{applied, texts};
use crate::test_support::report_tty::{apply_text, configured_tty, step};

fn labelled(failed_label_limit: usize) -> ReportConfig {
	ReportConfig {
		failed_label_limit,
		..ReportConfig::default()
	}
}

fn failing_run(name_list: &[&str]) -> Vec<Record> {
	let mut record_list = vec![report::report_run_started(Some((6, 30)))];
	for (id, name) in (1..).zip(name_list) {
		record_list.push(report::row_waiting(id, name));
	}
	for id in (1..=u32::try_from(name_list.len()).unwrap()).rev() {
		record_list.push(report::row_finished(id, ReportOutcome::Failed, 5));
	}
	record_list
}

fn summary(failed: u64) -> Record {
	report::report_summary(Some(failed), TaskOutcome::Failed, 0, failed, 9)
}

fn last_line(name_list: &[&str], config: ReportConfig) -> String {
	let mut record_list = failing_run(name_list);
	record_list.push(summary(u64::try_from(name_list.len()).unwrap()));
	texts(&applied(&record_list, config)).pop().unwrap()
}

#[test]
fn failed_labels_end_the_summary_in_the_order_they_ended() {
	let name_list = ["typos", "test", "clippy"];
	for (failed_label_limit, expected) in [
		(0, "KO 0|3/3 9ms"),
		(1, "KO 0|3/3 9ms clippy +2"),
		(2, "KO 0|3/3 9ms clippy test +1"),
		(3, "KO 0|3/3 9ms clippy test typos"),
		(usize::MAX, "KO 0|3/3 9ms clippy test typos"),
	] {
		assert_eq!(
			last_line(&name_list, labelled(failed_label_limit)),
			expected
		);
	}
}

#[test]
fn only_failed_rows_are_named_shown_or_not() {
	let mut record_list = failing_run(&["typos"]);
	for (id, name, outcome) in [
		(5, "passed", ReportOutcome::Passed),
		(6, "cached", ReportOutcome::Cached),
		(7, "skipped", ReportOutcome::Skipped),
	] {
		record_list.push(report::row_waiting(id, name));
		record_list.push(report::row_finished(id, outcome, 5));
	}
	record_list.push(summary(1));
	for shown in [
		ReportShown::Every,
		ReportShown::Executed,
		ReportShown::Failed,
	] {
		let config = ReportConfig {
			shown,
			..labelled(5)
		};
		let line = texts(&applied(&record_list, config)).pop();
		assert_eq!(line.as_deref(), Some("KO 0|1/1 9ms typos"));
	}
}

#[test]
fn run_without_a_failed_row_names_nothing() {
	let passed = report::passed_summary(Some(2), Some(1), 3, 9);
	let config = ReportConfig {
		tally: ReportTally::Every,
		..labelled(5)
	};
	assert_eq!(
		texts(&applied(&[passed], config)),
		["OK 3|0/3 CACHE 2 SKIP 1 9ms"]
	);
	let forced = report::report_summary(Some(0), TaskOutcome::Failed, 1, 1, 9);
	assert_eq!(texts(&applied(&[forced], config)), ["KO 1|0/1 9ms"]);
}

#[test]
fn failed_row_of_an_unknown_label_is_only_counted() {
	let unknown = report::row_finished(9, ReportOutcome::Failed, 5);
	assert_eq!(
		texts(&applied(&[unknown.clone(), summary(1)], labelled(5))),
		["KO 0|1/1 9ms"]
	);
	let mut record_list = failing_run(&["typos"]);
	record_list.extend([unknown, summary(2)]);
	let line = texts(&applied(&record_list, labelled(5))).pop();
	assert_eq!(line.as_deref(), Some("KO 0|2/2 9ms typos +1"));
}

#[test]
fn every_character_a_label_may_hold_is_kept() {
	assert_eq!(
		last_line(&["a.b:c_d-e", "2s", "0"], labelled(9)),
		"KO 0|3/3 9ms 0 2s a.b:c_d-e"
	);
}

#[test]
fn terminal_narrower_than_the_summary_keeps_every_label() {
	let mut solo = configured_tty(labelled(2));
	for record in failing_run(&["typos", "integration-test", "clippy"]) {
		step(&mut solo, &record);
	}
	let drawn = apply_text(&mut solo, &summary(3));
	assert!(
		drawn.ends_with("KO   0|3/3\t9ms clippy integration-test +1\r\n"),
		"{drawn:?}"
	);
}
