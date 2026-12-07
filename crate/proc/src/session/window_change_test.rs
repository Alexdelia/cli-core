use jiff::Timestamp;
use std::cell::Cell;
use std::io;
use std::time::Duration;

use ui::test_support::run_input::at;
use ui::test_support::size_handle::SizeHandle;
use ui::{Event, Record, TaskOutcome, TerminalSize};

use crate::test_support::debug_record::debug_list;
use crate::test_support::live_session::paused_live_session_resizing;
use crate::test_support::marking::marking;
use crate::test_support::paused_session::paused_session_through;
use crate::test_support::refused_window_change::RefusedWindowChange;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::window_changing_source::WindowChangingSource;

const INITIAL: TerminalSize = TerminalSize { rows: 24, cols: 80 };
const RESIZED: TerminalSize = TerminalSize { rows: 10, cols: 40 };
const CHANGED_AT: Duration = Duration::from_millis(100);
const BODY_LENGTH: Duration = Duration::from_millis(200);

fn resized_list(record_list: &[Record]) -> Vec<(Timestamp, TerminalSize)> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::Resized(size) = record.event {
				Some((record.at, size))
			} else {
				None
			}
		})
		.collect()
}

#[test]
fn window_change_records_the_new_size_without_output() {
	let runner = ScriptedRunner::default();
	let size = SizeHandle::new(Some(INITIAL));
	let body_size = size.clone();
	let signal_source = WindowChangingSource::new(vec![CHANGED_AT]);
	let run = paused_live_session_resizing(&runner, size, &signal_source, async |session| {
		body_size.set(Some(RESIZED));
		session.clock().sleep(BODY_LENGTH).await;
	});
	assert_eq!(run.run.end.outcome, TaskOutcome::Passed);
	let changed_at = at(0) + CHANGED_AT;
	assert_eq!(resized_list(&run.run.record_list), [(changed_at, RESIZED)]);
}

#[test]
fn window_change_without_new_size_records_nothing() {
	let runner = ScriptedRunner::default();
	let signal_source = WindowChangingSource::new(vec![CHANGED_AT]);
	let run = paused_live_session_resizing(
		&runner,
		SizeHandle::new(Some(INITIAL)),
		&signal_source,
		async |session| session.clock().sleep(BODY_LENGTH).await,
	);
	assert_eq!(
		resized_list(&run.run.record_list),
		Vec::<(Timestamp, TerminalSize)>::new()
	);
}

#[test]
fn refused_window_change_is_a_debug_record() {
	let runner = ScriptedRunner::default();
	let ran = Cell::new(false);
	let run = paused_live_session_resizing(
		&runner,
		SizeHandle::new(Some(INITIAL)),
		&RefusedWindowChange,
		marking(&ran),
	);
	assert!(ran.get());
	assert_eq!(run.run.end.outcome, TaskOutcome::Passed);
	assert_eq!(
		debug_list(&run.run.record_list),
		[(
			"proc::session::window_change".to_owned(),
			"cannot listen for window changes: permission denied".to_owned()
		)]
	);
}

#[test]
fn window_change_is_not_listened_without_a_live_view() {
	let runner = ScriptedRunner::default();
	let ran = Cell::new(false);
	let run = paused_session_through(
		&runner,
		&RefusedWindowChange,
		Box::new(io::sink()),
		marking(&ran),
	);
	assert!(ran.get());
	assert_eq!(run.end.outcome, TaskOutcome::Passed);
	assert_eq!(debug_list(&run.record_list), Vec::<(String, String)>::new());
}
