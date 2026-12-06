use jiff::Timestamp;

use super::{ChildExit, Event, Record, TaskId, TaskOutcome, TransformId, encode};
use crate::label;

fn finished(exit: Option<ChildExit>) -> Record {
	Record {
		at: Timestamp::UNIX_EPOCH,
		event: Event::TaskFinished {
			duration_ms: 1500,
			exit,
			outcome: TaskOutcome::Passed,
		},
		seq: 7,
		task: Some(TaskId(2)),
	}
}

#[test]
fn task_finished_without_exit_omits_it() {
	assert_eq!(
		encode(&finished(None)),
		r#"{"at":"1970-01-01T00:00:00Z","event":{"task_finished":{"duration_ms":1500,"outcome":"passed"}},"seq":7,"task":2}"#
	);
}

#[test]
fn task_started_without_invocation_omits_it() {
	let record = Record {
		at: Timestamp::UNIX_EPOCH,
		event: Event::TaskStarted {
			command: None,
			invocation: None,
			label: label!("build"),
			transform: vec![TransformId::Default],
		},
		seq: 1,
		task: Some(TaskId(0)),
	};
	assert_eq!(
		encode(&record),
		r#"{"at":"1970-01-01T00:00:00Z","event":{"task_started":{"command":null,"label":"build","transform":["default"]}},"seq":1,"task":0}"#
	);
}

#[test]
fn task_finished_exit_shape() {
	let line = encode(&finished(Some(ChildExit::Signal(9))));
	assert!(
		line.contains(r#""duration_ms":1500,"exit":{"signal":9},"outcome":"passed"}}"#),
		"{line}"
	);
}

#[test]
fn child_exit_code_shape() {
	let line = encode(&finished(Some(ChildExit::Code(3))));
	assert!(line.contains(r#""exit":{"code":3}"#), "{line}");
}
