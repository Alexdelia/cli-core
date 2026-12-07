use std::thread;

use tracing::subscriber::with_default;
use tracing_subscriber::filter::Targets;
use ui::Level;

use super::journal_dispatch::default_log_filter;
use crate::diagnostic::PreSessionBuffer;
use crate::test_support::debug_record::{debug_level_list, debug_list};
use crate::test_support::paused_session::paused_session_traced;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::trace_recorder::recorded_under_trace;

fn pair(target: &str, message: &str) -> (String, String) {
	(target.to_owned(), message.to_owned())
}

fn emit_targeted() {
	tracing::debug!(target: "proc::session", "dropped");
	tracing::info!(target: "proc::session", "kept info");
	tracing::trace!(target: "once::validity", "kept trace");
	tracing::error!(target: "cli", "dropped");
}

fn emit_config() {
	tracing::debug!(target: "cli::config", "config resolved");
	tracing::trace!(target: "cli::config", "filtered out");
}

#[test]
fn env_filter_limits_target() {
	let filter: Targets = "once=trace,proc=info".parse().unwrap();
	let run = paused_session_traced(
		&ScriptedRunner::default(),
		filter,
		PreSessionBuffer::default(),
		async |_| emit_targeted(),
	);
	assert_eq!(
		debug_list(&run.record_list),
		[
			pair("proc::session", "kept info"),
			pair("once::validity", "kept trace")
		]
	);
}

#[test]
fn trace_subscriber_receives_every_targeted_event() {
	assert_eq!(
		recorded_under_trace(emit_targeted),
		["dropped", "kept info", "kept trace", "dropped"]
	);
	assert_eq!(
		recorded_under_trace(emit_config),
		["config resolved", "filtered out"]
	);
}

#[test]
fn pre_session_event_reaches_the_log() {
	let buffer = PreSessionBuffer::default();
	with_default(buffer.subscriber(default_log_filter()), emit_config);
	let run = paused_session_traced(
		&ScriptedRunner::default(),
		default_log_filter(),
		buffer,
		async |_| (),
	);
	assert_eq!(
		debug_list(&run.record_list),
		[pair("cli::config", "config resolved")]
	);
}

#[test]
fn event_of_another_thread_reaches_the_log_at_session_end() {
	let buffer = PreSessionBuffer::default();
	let subscriber = buffer.subscriber(default_log_filter());
	let run = paused_session_traced(
		&ScriptedRunner::default(),
		default_log_filter(),
		buffer,
		async |_| {
			thread::scope(|scope| {
				let _worker = scope.spawn(|| {
					with_default(subscriber, || {
						tracing::debug!(target: "proc::thread", "elsewhere");
					});
				});
			});
		},
	);
	assert_eq!(
		debug_list(&run.record_list),
		[pair("proc::thread", "elsewhere")]
	);
}

#[test]
fn dropped_pre_session_event_is_counted_in_the_log() {
	let buffer = PreSessionBuffer::bounded(1);
	with_default(buffer.subscriber(default_log_filter()), || {
		tracing::debug!(target: "cli", "first");
		tracing::debug!(target: "cli", "second");
	});
	let run = paused_session_traced(
		&ScriptedRunner::default(),
		default_log_filter(),
		buffer,
		async |_| (),
	);
	assert_eq!(
		debug_list(&run.record_list),
		[
			pair("cli", "second"),
			pair(
				"proc::diagnostic::pre_session_buffer",
				"dropped 1 earlier debug records"
			)
		]
	);
	assert_eq!(
		debug_level_list(&run.record_list),
		[Level::Debug, Level::Warn]
	);
}
