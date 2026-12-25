use ui::test_support::run_input::at;
use ui::{
	ChildExit, ChildLine, Event, Invocation, Record, RunHeader, Stream, TaskId, TaskOutcome,
	TransformId, label,
};

pub(crate) fn run_started(schema: u32) -> Record {
	Record {
		seq: 0,
		at: at(0),
		task: None,
		event: Event::RunStarted(RunHeader {
			schema,
			process: label!("exec"),
			argv: vec!["demo".to_owned(), "exec".to_owned()],
			cwd: "~".to_owned(),
			pid: 4242,
			version: "0.1.0".to_owned(),
			#[cfg(feature = "report")]
			report_mode: false,
			size: None,
			scope: None,
		}),
	}
}

pub(crate) fn task_started(task: u32, millisecond: i64, argv: &[&str], cwd: &str) -> Record {
	let invocation = Invocation {
		argv: argv.iter().map(|argument| (*argument).to_owned()).collect(),
		cwd: cwd.to_owned(),
		env: Vec::new(),
		env_cleared: false,
		env_removed: Vec::new(),
	};
	started(task, millisecond, Some(invocation))
}

pub(crate) fn task_started_without_invocation(task: u32, millisecond: i64) -> Record {
	started(task, millisecond, None)
}

pub(crate) fn task_output(task: u32, millisecond: i64, stream: Stream, text: &str) -> Record {
	Record {
		seq: 0,
		at: at(millisecond),
		task: Some(TaskId(task)),
		event: Event::TaskOutput {
			stream,
			line: ChildLine::new(text),
		},
	}
}

pub(crate) fn task_partial(task: u32, millisecond: i64, stream: Stream, text: &str) -> Record {
	Record {
		seq: 0,
		at: at(millisecond),
		task: Some(TaskId(task)),
		event: Event::TaskPartial {
			stream,
			line: ChildLine::new(text),
		},
	}
}

pub(crate) fn task_finished(
	task: u32,
	millisecond: i64,
	duration_ms: u64,
	exit: Option<ChildExit>,
) -> Record {
	Record {
		seq: 0,
		at: at(millisecond),
		task: Some(TaskId(task)),
		event: Event::TaskFinished {
			outcome: TaskOutcome::Failed,
			duration_ms,
			exit,
		},
	}
}

fn started(task: u32, millisecond: i64, invocation: Option<Invocation>) -> Record {
	Record {
		seq: 0,
		at: at(millisecond),
		task: Some(TaskId(task)),
		event: Event::TaskStarted {
			label: label!("task"),
			command: None,
			transform: vec![TransformId::Default],
			invocation,
		},
	}
}

pub(crate) fn seq_where(record_list: &[Record], found: impl Fn(&Record) -> bool) -> u64 {
	record_list
		.iter()
		.find(|record| found(record))
		.map(|record| record.seq)
		.unwrap()
}

pub(crate) fn first_seq(record_list: &[Record], id: TaskId) -> u64 {
	seq_where(record_list, |record| record.task == Some(id))
}

pub(crate) fn finished_seq(record_list: &[Record], id: TaskId) -> u64 {
	seq_where(record_list, |record| {
		record.task == Some(id)
			&& matches!(
				record.event,
				Event::TaskFinished {
					duration_ms: _duration_ms,
					exit: _exit,
					outcome: _outcome,
				}
			)
	})
}
