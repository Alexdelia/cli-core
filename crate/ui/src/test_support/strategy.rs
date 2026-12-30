use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;
use proptest::prelude::*;
use proptest::strategy::Union;

use super::sample_list;
use crate::event::{
	ChildExit, ChildLine, EnvOverride, Event, Invocation, Notice, Record, RunHeader, RunScope,
	SCHEMA, Stream, TaskId, TaskOutcome, TerminalSize, TransformId,
};
use crate::prose_part::ProsePart;
use crate::resource::{self, Command, Label, path};
use crate::{Fragment, Level, Prose};

const TEXT: &str = "[{}\\n\\r\\t \"\\\\a-z0-9]{0,24}";

fn label() -> impl Strategy<Value = Label> {
	"[a-z0-9][a-z0-9._:-]{0,12}".prop_map(|text| Label::parse(&text).unwrap())
}

fn argv() -> impl Strategy<Value = Vec<String>> {
	prop::collection::vec(TEXT, 0..4)
}

fn sampled_fragment() -> impl Strategy<Value = Fragment> {
	prop::sample::select(sample_list()).prop_map(|(_name, fragment)| fragment)
}

fn fragment() -> impl Strategy<Value = Fragment> {
	let mut strategy_list = vec![
		sampled_fragment().boxed(),
		any::<u64>()
			.prop_map(|millisecond| resource::duration(Duration::from_millis(millisecond)))
			.boxed(),
		any::<u64>()
			.prop_map(|second| resource::elapsed(Duration::from_secs(second)))
			.boxed(),
		label().prop_map(resource::label).boxed(),
		TEXT.prop_map(|text| path::file(Path::new(&text))).boxed(),
		TEXT.prop_map(|text| path::log(Path::new(&text))).boxed(),
		(any::<u64>(), any::<u64>())
			.prop_map(|(done, total)| resource::count(done, total))
			.boxed(),
		any::<u64>().prop_map(resource::number).boxed(),
		argv()
			.prop_map(|argv| resource::command(&borrowed(&argv)))
			.boxed(),
	];
	#[cfg(feature = "age")]
	strategy_list.push(
		any::<u64>()
			.prop_map(|second| resource::age(Duration::from_secs(second)))
			.boxed(),
	);
	#[cfg(feature = "env")]
	strategy_list.push(
		(TEXT, TEXT)
			.prop_map(|(name, value)| resource::env(&name, &value))
			.boxed(),
	);
	Union::new(strategy_list)
}

fn borrowed(argv: &[String]) -> Vec<&str> {
	argv.iter().map(String::as_str).collect()
}

fn prose() -> impl Strategy<Value = Prose> {
	prop::collection::vec(
		prop_oneof![
			TEXT.prop_map(ProsePart::Text),
			fragment().prop_map(ProsePart::Fragment),
		],
		0..5,
	)
	.prop_map(Prose::new)
}

fn notice() -> impl Strategy<Value = Notice> {
	(prop::option::of(prose()), prose()).prop_map(|(help, prose)| Notice { help, prose })
}

fn level() -> impl Strategy<Value = Level> {
	prop::sample::select(
		&[
			Level::Debug,
			Level::Error,
			Level::Info,
			Level::Trace,
			Level::Warn,
		][..],
	)
}

fn terminal_size() -> impl Strategy<Value = TerminalSize> {
	(any::<u16>(), any::<u16>()).prop_map(|(col_count, row_count)| TerminalSize {
		cols: col_count,
		rows: row_count,
	})
}

fn run_scope() -> impl Strategy<Value = RunScope> {
	(TEXT, TEXT).prop_map(|(label, path)| RunScope { label, path })
}

fn header() -> impl Strategy<Value = RunHeader> {
	(
		argv(),
		TEXT,
		any::<u32>(),
		label(),
		prop::option::of(run_scope()),
		prop::option::of(terminal_size()),
		TEXT,
	)
		.prop_map(
			|(argv, cwd, pid, process, scope, size, version)| RunHeader {
				argv,
				cwd,
				pid,
				process,
				#[cfg(feature = "report")]
				report_mode: false,
				schema: SCHEMA,
				scope,
				size,
				version,
			},
		)
}

fn outcome() -> impl Strategy<Value = TaskOutcome> {
	prop::sample::select(
		&[
			TaskOutcome::Failed,
			TaskOutcome::Passed,
			TaskOutcome::Skipped,
		][..],
	)
}

fn stream() -> impl Strategy<Value = Stream> {
	prop::sample::select(&[Stream::Stderr, Stream::Stdout][..])
}

fn child_line() -> impl Strategy<Value = ChildLine> {
	prop::collection::vec(any::<u8>(), 0..32).prop_map(ChildLine::new)
}

fn env_override() -> impl Strategy<Value = EnvOverride> {
	(TEXT, prop::option::of(TEXT)).prop_map(|(name, value)| EnvOverride { name, value })
}

fn invocation() -> impl Strategy<Value = Invocation> {
	(
		argv(),
		TEXT,
		prop::collection::vec(env_override(), 0..3),
		any::<bool>(),
		prop::collection::vec(TEXT, 0..3),
	)
		.prop_map(|(argv, cwd, env, env_cleared, env_removed)| Invocation {
			argv,
			cwd,
			env,
			env_cleared,
			env_removed,
		})
}

fn child_exit() -> impl Strategy<Value = ChildExit> {
	prop_oneof![
		any::<i32>().prop_map(ChildExit::Code),
		any::<i32>().prop_map(ChildExit::Signal),
	]
}

fn task_started() -> impl Strategy<Value = Event> {
	(
		prop::option::of(argv().prop_map(|argv| Command { argv })),
		prop::option::of(invocation()),
		label(),
		prop::collection::vec(Just(TransformId::Default), 0..3),
	)
		.prop_map(
			|(command, invocation, label, transform)| Event::TaskStarted {
				command,
				invocation,
				label,
				transform,
			},
		)
}

fn task_event() -> impl Strategy<Value = Event> {
	prop_oneof![
		task_started(),
		(child_line(), stream()).prop_map(|(line, stream)| Event::TaskOutput { line, stream }),
		(child_line(), stream()).prop_map(|(line, stream)| Event::TaskPartial { line, stream }),
		(any::<u64>(), prop::option::of(child_exit()), outcome()).prop_map(
			|(duration_ms, exit, outcome)| Event::TaskFinished {
				duration_ms,
				exit,
				outcome,
			}
		),
		Just(Event::Tick),
		prose().prop_map(|fact| Event::TaskFact { fact }),
	]
}

fn run_event() -> impl Strategy<Value = Event> {
	prop_oneof![
		header().prop_map(Event::RunStarted),
		terminal_size().prop_map(Event::Resized),
		(level(), TEXT, TEXT).prop_map(|(level, message, target)| Event::Debug {
			level,
			message,
			target,
		}),
		prop::collection::vec(fragment(), 0..4).prop_map(Event::Info),
		notice().prop_map(Event::Warn),
		notice().prop_map(Event::Error),
		(
			any::<u64>(),
			outcome(),
			any::<u64>(),
			any::<u64>(),
			any::<u64>()
		)
			.prop_map(
				|(duration_ms, outcome, passed, total, waiting)| Event::Summary {
					cached: None,
					failed: None,
					duration_ms,
					outcome,
					passed,
					skipped: None,
					total,
					waiting,
				}
			),
	]
}

pub(crate) fn record() -> impl Strategy<Value = Record> {
	(
		(0..4_000_000_000_i64, 0..1_000_000_000_i32),
		prop_oneof![5 => task_event(), 7 => run_event()],
		any::<u64>(),
		prop::option::of(any::<u32>().prop_map(TaskId)),
	)
		.prop_map(|((second, nanosecond), event, seq, task)| Record {
			at: Timestamp::new(second, nanosecond).unwrap(),
			event,
			seq,
			task,
		})
}
