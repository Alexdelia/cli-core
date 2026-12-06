use super::Sink;
use crate::event::{Stream, TaskId};

#[test]
fn console_stream_only_for_terminal_sink() {
	assert_eq!(Sink::Stdout.console_stream(), Some(Stream::Stdout));
	assert_eq!(Sink::Stderr.console_stream(), Some(Stream::Stderr));
	assert_eq!(Sink::RunLog.console_stream(), None);
	assert_eq!(Sink::TaskLog(TaskId(1)).console_stream(), None);
}
