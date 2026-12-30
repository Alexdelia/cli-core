use super::Sink;
use crate::event::{Stream, TaskId};

#[test]
fn console_stream_only_for_terminal_sink() {
	assert_eq!(Sink::Stdout.console_stream(), Some(Stream::Stdout));
	assert_eq!(Sink::Stderr.console_stream(), Some(Stream::Stderr));
	assert_eq!(Sink::RunLog.console_stream(), None);
	assert_eq!(Sink::TaskLog(TaskId(1)).console_stream(), None);
}

#[test]
fn only_a_task_log_names_its_task() {
	assert_eq!(Sink::TaskLog(TaskId(1)).task(), Some(TaskId(1)));
	for sink in [Sink::Stdout, Sink::Stderr, Sink::RunLog] {
		assert_eq!(sink.task(), None);
	}
}
