use crate::event::TerminalSize;
use crate::report::{ReportConfig, ReportOutcome};
use crate::test_support::report;
use crate::test_support::report_tty::{apply_text, configured_tty};
use crate::test_support::screen::history_in;

const OLD_TEXT: &str = "OK old 1ms\r\nWAIT";
const SCREEN: TerminalSize = TerminalSize { cols: 60, rows: 12 };

fn shown_after_each_record(clear_screen: bool) -> Vec<Vec<String>> {
	let mut solo = configured_tty(ReportConfig {
		clear_screen,
		..ReportConfig::default()
	});
	let mut written = format!("{OLD_TEXT}\r\n");
	[
		report::report_run_started(Some((SCREEN.rows, SCREEN.cols))),
		report::row_waiting(1, "typos"),
		report::row_waiting(2, "rustfmt"),
		report::row_finished(1, ReportOutcome::Passed, 5),
		report::row_finished(2, ReportOutcome::Passed, 6),
		report::passed_summary(None, None, 2, 9),
	]
	.iter()
	.map(|record| {
		written.push_str(&apply_text(&mut solo, record));
		history_in(SCREEN, written.as_bytes())
			.unwrap()
			.into_iter()
			.filter(|line| !line.is_empty())
			.collect()
	})
	.collect()
}

fn holds(line_list: &[String], part: &str) -> bool {
	line_list.iter().any(|line| line.contains(part))
}

#[test]
fn old_text_stays_until_the_first_permanent_line() {
	let screen_list = shown_after_each_record(true);
	for screen in &screen_list[..3] {
		assert_eq!(screen[0], "OK old 1ms", "{screen:?}");
	}
	for screen in &screen_list[3..] {
		assert!(!holds(screen, "old"), "{screen:?}");
		assert!(screen[0].contains("typos"), "{screen:?}");
	}
}

#[test]
fn screen_is_emptied_once() {
	let last = shown_after_each_record(true).pop().unwrap();
	assert_eq!(last.len(), 3, "{last:?}");
	assert!(holds(&last, "typos") && holds(&last, "rustfmt"), "{last:?}");
}

#[test]
fn report_not_asked_to_clear_writes_below_the_old_text() {
	let last = shown_after_each_record(false).pop().unwrap();
	assert_eq!(last[0], "OK old 1ms");
	assert_eq!(last.len(), 5, "{last:?}");
}
