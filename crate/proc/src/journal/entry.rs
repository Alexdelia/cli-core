use std::io;

use jiff::Timestamp;
use ui::{EventLog, Fragment, Label, Level, Notice, Prose, TaskEnd, TaskId, TaskStart};

use super::backlog::Backlog;
use super::latch::Latch;
use super::queue_budget::QueuePermit;
#[cfg(feature = "report")]
use super::report_entry::ReportEntry;
use crate::runner::ChildChunk;

pub(super) enum Entry {
	Debug {
		at: Timestamp,
		level: Level,
		message: String,
		target: String,
	},
	Draw {
		byte_list: Vec<u8>,
		permit: QueuePermit,
	},
	Error {
		at: Timestamp,
		notice: Notice,
		task: Option<TaskId>,
	},
	Fact {
		at: Timestamp,
		fact: Prose,
		id: TaskId,
	},
	FinishTask {
		at: Timestamp,
		end: TaskEnd,
		id: TaskId,
	},
	HoldLive {
		at: Timestamp,
	},
	Info {
		at: Timestamp,
		fragment_list: Vec<Fragment>,
		task: Option<TaskId>,
	},
	LogFailed {
		at: Timestamp,
		error: io::Error,
	},
	LogPointer {
		at: Timestamp,
		label: Label,
		task: Option<TaskId>,
	},
	Output {
		at: Timestamp,
		chunk: ChildChunk,
		id: TaskId,
		permit: QueuePermit,
	},
	ReleaseLive {
		at: Timestamp,
	},
	#[cfg(feature = "report")]
	Report(ReportEntry),
	RunTick {
		at: Timestamp,
		permit: QueuePermit,
	},
	SizeCheck {
		at: Timestamp,
	},
	Task {
		at: Timestamp,
		id: TaskId,
		start: Box<TaskStart>,
	},
	Tick {
		at: Timestamp,
		id: TaskId,
	},
	Warn {
		at: Timestamp,
		notice: Notice,
		task: Option<TaskId>,
	},
}

impl Entry {
	pub(super) fn apply(self, log: &mut EventLog<'_>, latch: &mut Latch, backlog: &mut Backlog) {
		match self {
			Self::Task { at, id, start } => latch.observe(log.task(at, id, *start)),
			Self::Output {
				at,
				id,
				chunk,
				permit,
			} => {
				Self::apply_output(log, latch, backlog, at, id, chunk, permit);
			}
			Self::Tick { at, id } => latch.observe(log.tick(at, Some(id))),
			Self::RunTick { at, permit } => {
				latch.observe(log.tick(at, None));
				backlog.hold_until_flushed(permit);
			}
			Self::Fact { at, fact, id } => latch.observe(log.fact(at, id, fact)),
			Self::FinishTask { at, id, end } => latch.observe(log.finish_task(at, id, end)),
			Self::Info {
				at,
				task,
				fragment_list,
			} => latch.observe(log.info(at, task, fragment_list)),
			Self::LogFailed { at, error } => latch.observe(log.log_failed(at, &error)),
			Self::LogPointer { at, label, task } => {
				latch.observe(log.log_pointer(at, task, &label));
			}
			#[cfg(feature = "report")]
			Self::Report(entry) => entry.apply(log, latch),
			Self::Warn { at, task, notice } => latch.observe(log.warn(at, task, notice)),
			Self::Error { at, task, notice } => latch.observe(log.error(at, task, notice)),
			Self::Debug {
				at,
				level,
				target,
				message,
			} => latch.observe(log.debug(at, level, target, message)),
			Self::SizeCheck { at } => latch.observe(log.check_size(at)),
			Self::Draw { byte_list, permit } => {
				latch.observe(log.draw(&byte_list));
				backlog.hold_until_flushed(permit);
			}
			Self::HoldLive { at } => latch.observe(log.hold_live(at)),
			Self::ReleaseLive { at } => latch.observe(log.release_live(at)),
		}
	}

	fn apply_output(
		log: &mut EventLog<'_>,
		latch: &mut Latch,
		backlog: &mut Backlog,
		at: Timestamp,
		id: TaskId,
		chunk: ChildChunk,
		permit: QueuePermit,
	) {
		for line in chunk.line_list {
			if backlog.keeps_output() {
				latch.observe(log.output(at, id, chunk.stream, line));
			}
		}
		if let Some(line) = chunk.partial
			&& !backlog.abandoned()
		{
			latch.observe(log.partial(at, id, chunk.stream, line));
		}
		backlog.hold_until_flushed(permit);
	}
}
