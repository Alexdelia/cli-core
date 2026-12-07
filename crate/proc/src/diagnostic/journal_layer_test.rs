use tracing::Dispatch;
use tracing::dispatcher::get_default;
use tracing::subscriber::NoSubscriber;
use ui::{Level, TerminalSize};

use crate::test_support::debug_record::{debug_level_list, debug_list, debug_message_list};
use crate::test_support::paused_session::{paused_session, paused_tty_session};
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::trace_recorder::recorded_under_trace;

const SECRET: &str = "secret diagnostic";

#[test]
fn message_comes_first_then_each_field() {
	let run = paused_session(&ScriptedRunner::default(), async |_| {
		tracing::debug!(count = 3_u32, name = %"lease", path = ?"/tmp", "released {}", "now");
	});
	assert_eq!(
		debug_list(&run.record_list),
		[(
			module_path!().to_owned(),
			"released now count=3 name=lease path=\"/tmp\"".to_owned()
		)]
	);
}

fn emit_each_level() {
	tracing::trace!("trace");
	tracing::debug!("debug");
	tracing::info!("info");
	tracing::warn!("warn");
	tracing::error!("error");
}

fn emit_secret() {
	tracing::debug!("{SECRET}");
}

#[test]
fn debug_and_above_are_recorded_trace_is_dropped() {
	let run = paused_session(&ScriptedRunner::default(), async |_| emit_each_level());
	assert_eq!(
		debug_message_list(&run.record_list),
		["debug", "info", "warn", "error"]
	);
}

#[test]
fn trace_subscriber_receives_every_level_and_the_secret() {
	assert_eq!(
		recorded_under_trace(emit_each_level),
		["trace", "debug", "info", "warn", "error"]
	);
	assert_eq!(recorded_under_trace(emit_secret), [SECRET]);
}

#[test]
fn warn_event_keeps_its_level() {
	let run = paused_session(&ScriptedRunner::default(), async |_| {
		tracing::debug!("debug");
		tracing::info!("info");
		tracing::warn!("warn");
		tracing::error!("error");
	});
	assert_eq!(
		debug_level_list(&run.record_list),
		[Level::Debug, Level::Info, Level::Warn, Level::Error]
	);
}

#[test]
fn debug_record_never_reaches_stdout() {
	let size = TerminalSize { rows: 3, cols: 80 };
	let tty = paused_tty_session(&ScriptedRunner::default(), Vec::new(), size, async |_| {
		emit_secret();
	});
	assert_eq!(debug_message_list(&tty.run.record_list), [SECRET]);
	assert!(!String::from_utf8_lossy(&tty.screen).contains(SECRET));
	assert!(!tty.run_log.contains(SECRET));
}

#[test]
fn debug_outside_a_session_is_dropped() {
	emit_secret();
	let first = paused_session(&ScriptedRunner::default(), async |_| ());
	emit_secret();
	assert!(get_default(Dispatch::is::<NoSubscriber>));
	let second = paused_session(&ScriptedRunner::default(), async |_| ());
	assert_eq!(
		debug_list(&first.record_list),
		Vec::<(String, String)>::new()
	);
	assert_eq!(
		debug_list(&second.record_list),
		Vec::<(String, String)>::new()
	);
}

#[test]
fn field_only_event_has_no_leading_space() {
	let run = paused_session(&ScriptedRunner::default(), async |_| {
		tracing::debug!(count = 3_u32, name = %"lease");
	});
	assert_eq!(debug_message_list(&run.record_list), ["count=3 name=lease"]);
}
