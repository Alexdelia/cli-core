use std::collections::HashMap;
use std::mem;

use jiff::Timestamp;

use super::block::{LineShapes, ReportLine};
use super::diagnostic_budget::DiagnosticBudget;
use super::row::{RowPhase, RowState};
use super::{attachment, row_change, trace};
use crate::event::{Event, Record, ReportRowId, TaskId, TaskOutcome};
use crate::layout::{self, ReportCount, RunCount};
use crate::level::Level;
use crate::projection::RunState;
use crate::report::{ReportConfig, ReportTally, WindowedList};
use crate::resource::Label;

#[derive(Clone, Debug)]
pub(crate) enum Change {
	None,
	Permanent(Vec<ReportLine>),
	Redraw,
	Refresh,
	Tick,
}

#[derive(Debug)]
pub(crate) struct ReportState {
	pub budget: DiagnosticBudget,
	pub config: ReportConfig,
	pub failed_label_list: Vec<Label>,
	pub latest_at: Timestamp,
	pub next_sequence: u64,
	pub row_map: HashMap<ReportRowId, RowState>,
	pub trace_map: HashMap<TaskId, u64>,
}

impl ReportState {
	fn ended(
		&mut self,
		outcome: TaskOutcome,
		run: RunCount,
		(cached, skipped, waiting): (Option<u64>, Option<u64>, u64),
		duration_ms: u64,
		shapes: LineShapes,
	) -> Change {
		self.row_map.clear();
		self.trace_map.clear();
		let shown = |count: Option<u64>| {
			count
				.filter(|_| self.config.tally == ReportTally::Every)
				.unwrap_or(0)
		};
		let count = ReportCount {
			cached: shown(cached),
			run,
			skipped: shown(skipped),
			waiting,
		};
		let failed = self.take_failed(run.failed);
		let line = layout::report_failed_summary(outcome, count, duration_ms, &failed, shapes.main);
		Change::Permanent(vec![if failed.shown.is_empty() {
			ReportLine::cut(line)
		} else {
			ReportLine::whole(line)
		}])
	}

	fn event_change(
		&mut self,
		record: &Record,
		run_state: &RunState,
		shapes: LineShapes,
		show_debug: bool,
	) -> Change {
		match (record.event.clone(), record.task) {
			(
				Event::Debug {
					level,
					message,
					target,
				},
				_,
			) => debug_line(level, &target, &message, show_debug),
			(Event::Error(notice), _) => attachment::error(self, record, notice, shapes),
			(Event::Info(fragment_list), _) => {
				attachment::info(self, record, fragment_list, shapes)
			}
			(Event::ReportLogPointer { path }, _) => {
				attachment::pointer(self, record, &path, shapes)
			}
			(Event::Resized(_), _) => Change::Redraw,
			(
				Event::Summary {
					cached,
					duration_ms,
					failed,
					outcome,
					passed,
					skipped,
					total,
					waiting,
				},
				_,
			) => {
				let run = RunCount {
					failed: failed.unwrap_or(0),
					passed,
					total,
				};
				self.ended(
					outcome,
					run,
					(cached, skipped, waiting),
					duration_ms,
					shapes,
				)
			}
			(Event::Tick, _) => Change::Tick,
			(Event::Warn(notice), _) => attachment::warn(self, record, notice, shapes),
			(event, Some(id)) => self.task_change(event, id, record.at, run_state, shapes),
			(_, None) => Change::None,
		}
	}

	pub(crate) fn first_running(&self) -> Option<&RowState> {
		self.row_map
			.values()
			.filter(|row| row.phase() == RowPhase::Running)
			.min_by_key(|row| (row.started_at(), row.sequence()))
	}

	pub(crate) fn new(config: ReportConfig) -> Self {
		Self {
			budget: DiagnosticBudget::new(config),
			config,
			failed_label_list: Vec::new(),
			latest_at: Timestamp::UNIX_EPOCH,
			next_sequence: 0,
			row_map: HashMap::new(),
			trace_map: HashMap::new(),
		}
	}

	pub(crate) fn note_failed(&mut self, label: &Label) {
		if self.failed_label_list.len() < self.config.failed_label_limit {
			self.failed_label_list.push(label.clone());
		}
	}

	pub(crate) fn process(
		&mut self,
		record: &Record,
		run_state: &RunState,
		shapes: LineShapes,
		show_debug: bool,
	) -> Change {
		self.latest_at = self.latest_at.max(record.at);
		self.event_change(record, run_state, shapes, show_debug)
	}

	fn take_failed(&mut self, failed_count: u64) -> WindowedList<Label> {
		let shown = mem::take(&mut self.failed_label_list);
		let hidden = usize::try_from(failed_count)
			.unwrap_or(usize::MAX)
			.saturating_sub(shown.len());
		WindowedList { hidden, shown }
	}

	pub(crate) const fn take_sequence(&mut self) -> u64 {
		self.next_sequence = self.next_sequence.saturating_add(1);
		self.next_sequence.saturating_sub(1)
	}

	fn task_change(
		&mut self,
		event: Event,
		id: TaskId,
		at: Timestamp,
		run_state: &RunState,
		shapes: LineShapes,
	) -> Change {
		let row = ReportRowId(id);
		match (event, self.config.verbose) {
			(Event::ReportDetail { block }, _) => attachment::detail(self, row, block),
			(Event::ReportProgress { progress }, _) => attachment::progress(self, row, progress),
			(
				Event::ReportRowFinished {
					duration_ms,
					outcome,
				},
				_,
			) => row_change::finished(self, row, outcome, duration_ms, shapes),
			(Event::ReportRowStarted { label }, _) => row_change::started(self, row, label, at),
			(Event::ReportRowWaiting { label }, _) => row_change::waiting(self, row, label, at),
			(
				Event::TaskFinished {
					duration_ms,
					exit: _exit,
					outcome,
				},
				true,
			) => trace::finished(self, id, run_state, outcome, duration_ms, shapes),
			(
				Event::TaskStarted {
					command: _command,
					invocation: _invocation,
					label: _label,
					transform: _transform,
				},
				true,
			) => trace::started(self, id),
			_ => Change::None,
		}
	}
}

fn debug_line(level: Level, target: &str, message: &str, show_debug: bool) -> Change {
	if show_debug {
		Change::Permanent(vec![ReportLine::diagnostic(layout::debug(
			level, target, message,
		))])
	} else {
		Change::None
	}
}
