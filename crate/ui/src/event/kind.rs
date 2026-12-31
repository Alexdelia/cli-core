use serde::{Deserialize, Serialize};

use super::child_exit::ChildExit;
use super::child_line::ChildLine;
use super::header::RunHeader;
use super::invocation::Invocation;
use super::notice::Notice;
use super::stream::Stream;
use super::task_outcome::TaskOutcome;
use super::terminal_size::TerminalSize;
use super::transform_id::TransformId;
use crate::fragment::Fragment;
use crate::level::Level;
use crate::prose::Prose;
#[cfg(feature = "report")]
use crate::report::{ReportDetailBlock, ReportOutcome, ReportProgress};
use crate::resource::{Command, Label};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
	Debug {
		#[serde(default)]
		level: Level,
		message: String,
		target: String,
	},
	Error(Notice),
	Info(Vec<Fragment>),
	#[cfg(feature = "report")]
	ReportDetail {
		block: ReportDetailBlock,
	},
	#[cfg(feature = "report")]
	ReportLogPointer {
		path: String,
	},
	#[cfg(feature = "report")]
	ReportProgress {
		progress: ReportProgress,
	},
	#[cfg(feature = "report")]
	ReportRowFinished {
		duration_ms: u64,
		outcome: ReportOutcome,
	},
	#[cfg(feature = "report")]
	ReportRowStarted {
		label: Label,
	},
	#[cfg(feature = "report")]
	ReportRowWaiting {
		label: Label,
	},
	Resized(TerminalSize),
	RunStarted(RunHeader),
	Summary {
		#[serde(default, skip_serializing_if = "Option::is_none")]
		cached: Option<u64>,
		duration_ms: u64,
		#[serde(default, skip_serializing_if = "Option::is_none")]
		failed: Option<u64>,
		outcome: TaskOutcome,
		passed: u64,
		#[serde(default, skip_serializing_if = "Option::is_none")]
		skipped: Option<u64>,
		total: u64,
		#[serde(default, skip_serializing_if = "is_default")]
		waiting: u64,
	},
	TaskFact {
		fact: Prose,
	},
	TaskFinished {
		duration_ms: u64,
		#[serde(default, skip_serializing_if = "Option::is_none")]
		exit: Option<ChildExit>,
		outcome: TaskOutcome,
	},
	TaskOutput {
		line: ChildLine,
		stream: Stream,
	},
	TaskPartial {
		line: ChildLine,
		stream: Stream,
	},
	TaskStarted {
		command: Option<Command>,
		#[serde(default, skip_serializing_if = "Option::is_none")]
		invocation: Option<Invocation>,
		label: Label,
		transform: Vec<TransformId>,
	},
	Tick,
	Warn(Notice),
}

fn is_default<T>(value: &T) -> bool
where
	T: Default + PartialEq,
{
	*value == T::default()
}
