use super::{Append, Frame, Sink, TaskLog};
use crate::core_theme::THEME;
use crate::event::{ChildLine, Event, Stream, TaskId};
use crate::layout::LineShape;
use crate::serializer::Plain;
use crate::test_support::script;
use crate::test_support::solo::Solo;

#[test]
fn task_log_is_plain_child_output() {
	let mut task_log = Solo::new(TaskLog);
	let mut frame = Vec::new();
	for record in [
		script::started(1, "build"),
		script::output_byte_record(1, b"10%\r100% \x1b[31mred\x1b[0m"),
		script::info(),
	] {
		frame.extend(task_log.apply(&record).0);
	}
	assert_eq!(frame, [(Sink::TaskLog(TaskId(1)), "100% red\n".to_owned())]);
}

#[test]
fn task_log_ignores_output_of_unknown_task() {
	let mut task_log = Solo::new(TaskLog);
	let record = script::at(
		Some(7),
		Event::TaskOutput {
			line: ChildLine::new("x"),
			stream: Stream::Stdout,
		},
	);
	assert_eq!(task_log.apply(&record), Frame::default());
}

#[test]
fn partial_never_reaches_disk() {
	let mut task_log = Solo::new(TaskLog);
	let mut append = Solo::new(Append::new(
		Box::new(Plain::new(&THEME)),
		false,
		Sink::RunLog,
		LineShape::Log,
	));
	let head = [
		script::run_started(Some((5, 40))),
		script::started(1, "build"),
	];
	task_log.feed(&head);
	append.feed(&head);
	let partial = script::partial(1, "Building 3/8");
	assert_eq!(task_log.apply(&partial), Frame::default());
	assert_eq!(append.apply(&partial), Frame::default());
}
