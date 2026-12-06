use super::event_file::write_event_file;
use super::live_run::live_run;
use crate::event::{SCHEMA, encode};
use crate::event_log::render_report;
use crate::test_support::captured::captured;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::script;

#[test]
fn render_report_equals_live_append_of_a_run_without_info() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (run_dir, live_out, live_err) = live_run(&root, PLAIN, None);
	let mut report = captured(None);
	render_report(&run_dir, &mut report.stdio, PLAIN, false, &|| false).unwrap();
	assert_eq!(report.out.text().unwrap(), live_out);
	assert_eq!(report.err.text().unwrap(), live_err);
}

#[test]
fn render_report_in_tty_mode_prints_final_line_on_stdout() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (run_dir, _live_out, _live_err) = live_run(&root, PLAIN, None);
	let mut report = captured(None);
	render_report(&run_dir, &mut report.stdio, TTY, false, &|| false).unwrap();
	let text = report.out.text().unwrap();
	assert!(text.contains("\x1b[33m\x1b[1mwarning"), "{text:?}");
	assert!(!text.contains("\x1b[?7l"), "{text:?}");
	assert_eq!(text.lines().count(), 17, "{text:?}");
	assert_eq!(report.err.text().unwrap(), "");
}

#[test]
fn render_report_other_schema_is_error() {
	let tmp = tempfile::tempdir().unwrap();
	let future_record = encode(&script::run_started(None)).replace(
		&format!("\"schema\":{SCHEMA}"),
		&format!("\"schema\":{}", SCHEMA.saturating_add(1)),
	);
	write_event_file(tmp.path(), &[future_record]);
	let mut report = captured(None);
	let error = render_report(tmp.path(), &mut report.stdio, PLAIN, false, &|| false).unwrap_err();
	assert!(
		error
			.to_string()
			.ends_with("has schema 4, this version reads schema 3")
	);
}
