use std::path::Path;

use jiff::{SignedDuration, Timestamp};

use crate::event::{
	ChildExit, ChildLine, Event, Notice, Record, RunHeader, RunScope, SCHEMA, Stream, TaskId,
	TaskOutcome, TerminalSize, TransformId,
};
use crate::fragment::Fragment;
use crate::label;
use crate::level::Level;
use crate::prose::Prose;
use crate::prose_part::ProsePart;
use crate::resource::{self, Command, Label, path};

pub(crate) fn at(task: Option<u32>, event: Event) -> Record {
	Record {
		at: Timestamp::UNIX_EPOCH,
		event,
		seq: 0,
		task: task.map(TaskId),
	}
}

pub(crate) fn timed(millisecond: i64, record: Record) -> Record {
	Record {
		at: Timestamp::UNIX_EPOCH
			.checked_add(SignedDuration::from_millis(millisecond))
			.unwrap(),
		..record
	}
}

pub(crate) fn run_started(size: Option<(u16, u16)>) -> Record {
	let terminal_size = size.map(|(row_count, col_count)| TerminalSize {
		cols: col_count,
		rows: row_count,
	});
	header(terminal_size, None)
}

pub(crate) fn run_started_in(scope: Option<RunScope>) -> Record {
	header(None, scope)
}

fn header(size: Option<TerminalSize>, scope: Option<RunScope>) -> Record {
	at(
		None,
		Event::RunStarted(RunHeader {
			argv: Vec::new(),
			cwd: "/".to_owned(),
			pid: 1,
			process: label!("doctor"),
			#[cfg(feature = "report")]
			report_mode: false,
			schema: SCHEMA,
			scope,
			size,
			version: "0".to_owned(),
		}),
	)
}

pub(crate) fn resized(row_count: u16, col_count: u16) -> Record {
	at(
		None,
		Event::Resized(TerminalSize {
			cols: col_count,
			rows: row_count,
		}),
	)
}

pub(crate) fn started(id: u32, name: &str) -> Record {
	task_started(id, name, None)
}

pub(crate) fn started_with(id: u32, name: &str, argv: &[&str]) -> Record {
	task_started(id, name, Some(Command::from(argv)))
}

fn task_started(id: u32, name: &str, command: Option<Command>) -> Record {
	at(
		Some(id),
		Event::TaskStarted {
			command,
			invocation: None,
			label: Label::parse(name).unwrap(),
			transform: vec![TransformId::Default],
		},
	)
}

pub(crate) fn tick(id: u32) -> Record {
	at(Some(id), Event::Tick)
}

pub(crate) fn run_tick() -> Record {
	at(None, Event::Tick)
}

pub(crate) fn debug() -> Record {
	at(
		None,
		Event::Debug {
			level: Level::Debug,
			message: "spawned".to_owned(),
			target: "proc".to_owned(),
		},
	)
}

pub(crate) fn output(id: u32, text: &str) -> Record {
	output_byte_record(id, text.as_bytes())
}

pub(crate) fn output_list(start_ms: i64, step_ms: i64, id: u32, count: usize) -> Vec<Record> {
	(1..=count)
		.zip((0_i64..).map(|index| start_ms.saturating_add(index.saturating_mul(step_ms))))
		.map(|(index, millisecond)| timed(millisecond, output(id, &format!("line {index}"))))
		.collect()
}

pub(crate) fn output_byte_record(id: u32, byte_list: &[u8]) -> Record {
	at(
		Some(id),
		Event::TaskOutput {
			line: ChildLine::new(byte_list),
			stream: Stream::Stdout,
		},
	)
}

pub(crate) fn partial(id: u32, text: &str) -> Record {
	partial_on(id, Stream::Stdout, text.as_bytes())
}

pub(crate) fn partial_on(id: u32, stream: Stream, byte_list: &[u8]) -> Record {
	at(
		Some(id),
		Event::TaskPartial {
			line: ChildLine::new(byte_list),
			stream,
		},
	)
}

pub(crate) fn finished(id: u32, outcome: TaskOutcome, duration_ms: u64) -> Record {
	at(
		Some(id),
		Event::TaskFinished {
			duration_ms,
			exit: None,
			outcome,
		},
	)
}

pub(crate) fn exited(id: u32, outcome: TaskOutcome, duration_ms: u64, exit: ChildExit) -> Record {
	at(
		Some(id),
		Event::TaskFinished {
			duration_ms,
			exit: Some(exit),
			outcome,
		},
	)
}

pub(crate) fn info() -> Record {
	at(None, Event::Info(vec![resource::label(label!("docker"))]))
}

fn text(text: &str) -> Prose {
	Prose::new(vec![ProsePart::Text(text.to_owned())])
}

pub(crate) fn warn(message: &str) -> Record {
	at(None, Event::Warn(text(message).into()))
}

pub(crate) fn error(message: &str) -> Record {
	at(None, Event::Error(text(message).into()))
}

pub(crate) fn error_with_help(message: &str, help: &str) -> Record {
	at(
		None,
		Event::Error(Notice {
			help: Some(text(help)),
			prose: text(message),
		}),
	)
}

fn diagnostic_notice(fragment: Fragment) -> Notice {
	Notice::from(Prose::new(vec![ProsePart::Fragment(fragment)]))
}

pub(crate) fn failing_diagnostic(id: u32, path: &str, line: u32, message: &str) -> Record {
	let fragment = resource::diagnostic(Some(path), Some(line), message);
	at(Some(id), Event::Error(diagnostic_notice(fragment)))
}

pub(crate) fn untouched_diagnostic(id: u32, path: &str, line: u32, message: &str) -> Record {
	let fragment = resource::diagnostic::untouched(Some(path), Some(line), message);
	at(Some(id), Event::Warn(diagnostic_notice(fragment)))
}

pub(crate) fn info_on(id: u32, log: &Path) -> Record {
	at(Some(id), Event::Info(vec![path::log(log)]))
}

pub(crate) fn summary(outcome: TaskOutcome, passed: u64, total: u64, duration_ms: u64) -> Record {
	at(
		None,
		Event::Summary {
			cached: None,
			failed: None,
			duration_ms,
			outcome,
			passed,
			skipped: None,
			total,
			waiting: 0,
		},
	)
}
