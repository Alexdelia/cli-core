use std::time::Duration;

use super::live::ActiveLine;
use super::live_window::LiveWindow;
use super::progress::ProgressLine;
use crate::label;
use crate::report::ReportProgressRow;
use crate::resource::{self, Label};

fn running(name: &str) -> ActiveLine {
	ActiveLine::RowRunning {
		elapsed: Duration::ZERO,
		label: Label::parse(name).unwrap(),
	}
}

fn trace(name: &str) -> ActiveLine {
	ActiveLine::Trace {
		command: None,
		elapsed: Duration::ZERO,
		label: Label::parse(name).unwrap(),
	}
}

fn waiting(name: &str) -> ActiveLine {
	ActiveLine::RowWaiting {
		label: Label::parse(name).unwrap(),
	}
}

fn name_list(window: &LiveWindow) -> Vec<String> {
	window
		.line_list
		.iter()
		.map(|line| match line.clone() {
			ActiveLine::Progress(_) => "progress".to_owned(),
			ActiveLine::RowRunning {
				elapsed: _elapsed,
				label,
			} => format!("run {label}", label = label.as_str()),
			ActiveLine::RowWaiting { label } => format!("wait {label}", label = label.as_str()),
			ActiveLine::Trace {
				command: _command,
				elapsed: _elapsed,
				label,
			} => format!("trace {label}", label = label.as_str()),
		})
		.collect()
}

#[test]
fn line_list_that_fits_is_kept_whole() {
	let window = LiveWindow::fit(vec![waiting("a"), running("b"), trace("c")], 3);
	assert_eq!(name_list(&window), ["wait a", "run b", "trace c"]);
	assert_eq!(window.folded_waiting_count, 0);
}

#[test]
fn running_rows_win_and_the_waiting_overflow_folds() {
	let line_list = vec![
		waiting("a"),
		waiting("b"),
		waiting("c"),
		running("d"),
		waiting("e"),
	];
	let window = LiveWindow::fit(line_list, 4);
	assert_eq!(name_list(&window), ["wait a", "wait b", "run d"]);
	assert_eq!(window.folded_waiting_count, 2);
}

#[test]
fn waiting_rows_alone_fold_after_the_first_ones() {
	let window = LiveWindow::fit(vec![waiting("a"), waiting("b"), waiting("c")], 2);
	assert_eq!(name_list(&window), ["wait a"]);
	assert_eq!(window.folded_waiting_count, 2);
}

#[test]
fn running_rows_filling_the_terminal_leave_the_last_line_to_the_fold() {
	let line_list = vec![waiting("a"), running("b"), running("c")];
	let window = LiveWindow::fit(line_list, 2);
	assert_eq!(name_list(&window), ["run c"]);
	assert_eq!(window.folded_waiting_count, 1);
}

#[test]
fn more_running_rows_than_the_terminal_keep_the_last_ones() {
	let line_list = vec![running("a"), running("b"), trace("c"), running("d")];
	let window = LiveWindow::fit(line_list, 2);
	assert_eq!(name_list(&window), ["trace c", "run d"]);
	assert_eq!(window.folded_waiting_count, 0);
}

#[test]
fn more_running_rows_than_the_terminal_still_fold_the_waiting_ones() {
	let line_list = vec![running("a"), running("b"), waiting("c"), running("d")];
	let window = LiveWindow::fit(line_list, 3);
	assert_eq!(name_list(&window), ["run b", "run d"]);
	assert_eq!(window.folded_waiting_count, 1);
}

#[test]
fn waiting_progress_rows_fold_like_waiting_rows() {
	let row = ReportProgressRow::waiting(resource::label(label!("database")), Duration::ZERO);
	let line_list = vec![
		running("a"),
		ActiveLine::Progress(ProgressLine::Wait(row.clone())),
		ActiveLine::Progress(ProgressLine::Active(row)),
	];
	let window = LiveWindow::fit(line_list, 2);
	assert_eq!(name_list(&window), ["progress"]);
	assert_eq!(window.folded_waiting_count, 1);
}
