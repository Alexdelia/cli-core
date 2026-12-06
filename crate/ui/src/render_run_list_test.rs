use std::io;

use super::render_run_list::render_run_list;
use crate::console::{Stdio, Terminal};
use crate::event::TaskOutcome;
use crate::label;
use crate::run_dir::RunSummary;
use crate::test_support::captured::captured;
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::preset_mode::{MARKUP, PLAIN};

fn run(name: &str, outcome: Option<TaskOutcome>) -> RunSummary {
	RunSummary {
		duration_ms: outcome.map(|_| 5),
		name: name.to_owned(),
		outcome,
		process: label!("doctor"),
		scope: None,
	}
}

#[test]
fn render_run_list_prints_one_line_per_run_on_stdout() {
	let mut out = captured(None);
	let list = [run("a", Some(TaskOutcome::Passed)), run("b", None)];
	render_run_list(&mut out.stdio, PLAIN, &list).unwrap();
	assert_eq!(out.out.text().unwrap(), "OK a 5ms\nRUN b\n");
	assert_eq!(out.err.text().unwrap(), "");
}

#[test]
fn render_run_list_markup_names_each_resource() {
	let mut out = captured(None);
	render_run_list(&mut out.stdio, MARKUP, &[run("a", None)]).unwrap();
	assert!(out.out.text().unwrap().contains("{outcome}RUN{/}"));
}

#[test]
fn render_run_list_write_failure_is_write_error() {
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(io::sink()),
		Terminal::default(),
	);
	let error = render_run_list(&mut stdio, PLAIN, &[run("a", None)]).unwrap_err();
	assert_eq!(error.to_string(), "cannot write output: no storage space");
}
