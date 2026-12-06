use std::io;
use std::path::Path;

use super::event_file::write_event_file;
use super::live_run::live_run;
use crate::console::{Mode, Stdio, Terminal};
use crate::event::encode;
use crate::event_log::render_run;
use crate::test_support::captured::captured;
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::script;

#[test]
fn render_run_equals_live_byte_stream() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (run_dir, live_out, live_err) = live_run(&root, TTY, Some((8, 40)));
	assert!(live_out.contains("\x1b[?7l"));
	assert_eq!(live_err, "");
	let mut replay = captured(None);
	render_run(&run_dir, &mut replay.stdio, TTY, false, &|| false).unwrap();
	assert_eq!(replay.out.text().unwrap(), live_out);
	assert_eq!(replay.err.text().unwrap(), "");
}

#[test]
fn render_run_append_splits_stderr_like_live() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (run_dir, live_out, live_err) = live_run(&root, PLAIN, None);
	assert_eq!(live_err, "warning: careful\n");
	let mut replay = captured(None);
	render_run(&run_dir, &mut replay.stdio, PLAIN, false, &|| false).unwrap();
	assert_eq!(replay.out.text().unwrap(), live_out);
	assert_eq!(replay.err.text().unwrap(), live_err);
}

#[test]
fn render_run_output_failure_is_write_error() {
	let tmp = tempfile::tempdir().unwrap();
	write_event_file(
		tmp.path(),
		&[encode(&script::run_started(None)), encode(&script::info())],
	);
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(io::sink()),
		Terminal::default(),
	);
	let error = render_run(tmp.path(), &mut stdio, PLAIN, false, &|| false).unwrap_err();
	assert_eq!(error.to_string(), "cannot write output: no storage space");
}

fn replayed_out(dir: &Path, mode: Mode) -> String {
	let mut replay = captured(None);
	render_run(dir, &mut replay.stdio, mode, false, &|| false).unwrap();
	replay.out.text().unwrap()
}

#[test]
fn replay_strips_control_sequence_from_stored_text() {
	let tmp = tempfile::tempdir().unwrap();
	let label_text = "\"text\":\"docker\"";
	let injected = "\"text\":\"dock\\u001b]0;pwned\\u0007\\u001b[2Jer\\r\"";
	let info = encode(&script::info());
	assert!(info.contains(label_text));
	write_event_file(
		tmp.path(),
		&[
			encode(&script::run_started(None)),
			info.replace(label_text, injected),
		],
	);
	let escaped = "dock\\e]0;pwned\\x07\\e[2Jer\\r";
	assert_eq!(
		replayed_out(tmp.path(), PLAIN),
		format!("info: {escaped}\n")
	);
	let ansi = replayed_out(tmp.path(), TTY);
	assert!(ansi.contains(escaped), "{ansi:?}");
	assert!(
		!ansi.contains("\x1b]") && !ansi.contains("\x1b[2J"),
		"{ansi:?}"
	);
	assert!(!ansi.contains('\x07'), "{ansi:?}");
}
