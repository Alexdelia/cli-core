use std::collections::HashMap;
use std::path::{Path, PathBuf};

use jiff::Timestamp;

use super::block::{self, LineShapes, ReportLine};
use super::row::{NoticeKind, RowPhase, RowState};
use super::{detail, progress};
use crate::event::{Event, Notice, Record, ReportRowId, TaskId, TaskOutcome};
use crate::fragment::Fragment;
use crate::layout;
use crate::level::Level;
use crate::projection::RunState;
use crate::report::{ReportConfig, ReportOutcome};
use crate::resource::Label;

#[derive(Clone, Debug)]
pub(crate) enum Change {
	None,
	Permanent(Vec<ReportLine>),
	Redraw,
	Tick,
}

#[derive(Debug)]
pub(crate) struct ReportState {
	pub config: ReportConfig,
	pub latest_at: Timestamp,
	pub next_sequence: u64,
	pub row_map: HashMap<ReportRowId, RowState>,
	pub trace_map: HashMap<TaskId, u64>,
}

impl ReportState {
	fn event_change(
		&mut self,
		record: &Record,
		run_state: &RunState,
		shapes: LineShapes,
		show_debug: bool,
	) -> Change {
		match record.event.clone() {
			Event::Debug {
				level,
				message,
				target,
			} => debug_line(level, &target, &message, show_debug),
			Event::Error(notice) => self.notice(record, NoticeKind::Error, &notice, shapes),
			Event::Info(fragment_list) => self.info(record, &fragment_list, shapes),
			Event::ReportDetail { block } => detail::attach(&mut self.row_map, record, block),
			Event::ReportProgress { progress } => {
				progress::attach(&mut self.row_map, record, progress)
			}
			Event::ReportLogPointer { path } => self.pointer(record, &path, shapes),
			Event::ReportRowFinished {
				duration_ms,
				outcome,
			} => self.row_finished(record, duration_ms, outcome, shapes),
			Event::ReportRowStarted { label } => self.row_started(record, &label),
			Event::ReportRowWaiting { label } => self.row_waiting(record, &label),
			Event::Resized(_) => Change::Redraw,
			Event::RunStarted(_header) => Change::None,
			Event::TaskOutput {
				line: _line,
				stream: _stream,
			}
			| Event::TaskPartial {
				line: _line,
				stream: _stream,
			} => Change::None,
			Event::Summary {
				duration_ms,
				failed,
				outcome,
				passed,
				total,
			} => self.summary(duration_ms, failed, outcome, passed, total, shapes),
			Event::TaskFinished {
				duration_ms,
				exit: _exit,
				outcome,
			} => self.task_finished(record, run_state, duration_ms, outcome, shapes),
			Event::TaskStarted {
				command: _command,
				invocation: _invocation,
				label: _label,
				transform: _transform,
			} => self.task_started(record),
			Event::Tick => Change::Tick,
			Event::Warn(notice) => self.notice(record, NoticeKind::Warn, &notice, shapes),
		}
	}

	fn info(&mut self, record: &Record, fragment_list: &[Fragment], shapes: LineShapes) -> Change {
		if let Some(task_id) = record.task
			&& let Some(row) = self.row_map.get_mut(&ReportRowId(task_id))
		{
			row.attach_info(fragment_list.to_vec());
			return Change::None;
		}
		if !self.config.verbose {
			return Change::None;
		}
		Change::Permanent(vec![ReportLine::whole(layout::info(
			fragment_list,
			shapes.main,
		))])
	}

	pub(crate) fn new(config: ReportConfig) -> Self {
		Self {
			config,
			latest_at: Timestamp::UNIX_EPOCH,
			next_sequence: 0,
			row_map: HashMap::new(),
			trace_map: HashMap::new(),
		}
	}

	const fn next_sequence(&mut self) -> u64 {
		self.next_sequence = self.next_sequence.saturating_add(1);
		self.next_sequence.saturating_sub(1)
	}

	fn notice(
		&mut self,
		record: &Record,
		kind: NoticeKind,
		notice: &Notice,
		shapes: LineShapes,
	) -> Change {
		if let Some(task_id) = record.task
			&& let Some(row) = self.row_map.get_mut(&ReportRowId(task_id))
		{
			match kind {
				NoticeKind::Error => row.attach_error(notice.clone()),
				NoticeKind::Warn => row.attach_warn(notice.clone()),
			}
			return Change::None;
		}
		let line_list = match kind {
			NoticeKind::Error => layout::error(notice, shapes.diagnostic),
			NoticeKind::Warn => layout::warn(notice, shapes.diagnostic),
		};
		Change::Permanent(line_list.into_iter().map(ReportLine::diagnostic).collect())
	}

	fn pointer(&mut self, record: &Record, path: &str, shapes: LineShapes) -> Change {
		if let Some(task_id) = record.task
			&& let Some(row) = self.row_map.get_mut(&ReportRowId(task_id))
		{
			row.attach_pointer(PathBuf::from(path));
			return Change::None;
		}
		Change::Permanent(vec![ReportLine::whole(layout::report_log_pointer(
			Path::new(path),
			shapes.main,
		))])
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
	fn row_finished(
		&mut self,
		record: &Record,
		duration_ms: u64,
		outcome: ReportOutcome,
		shapes: LineShapes,
	) -> Change {
		let Some(task_id) = record.task else {
			return Change::None;
		};
		let Some(row) = self.row_map.remove(&ReportRowId(task_id)) else {
			return Change::None;
		};
		Change::Permanent(block::row_block(
			self.config,
			&row,
			outcome,
			duration_ms,
			shapes,
		))
	}

	fn row_started(&mut self, record: &Record, label: &Label) -> Change {
		let Some(task_id) = record.task else {
			return Change::None;
		};
		let id = ReportRowId(task_id);
		if let Some(row) = self.row_map.get_mut(&id) {
			row.set_running(label.clone(), record.at);
		} else {
			let sequence = self.next_sequence();
			let row = RowState::new(label.clone(), RowPhase::Running, sequence, record.at);
			let _inserted = self.row_map.insert(id, row);
		}
		Change::Redraw
	}

	fn row_waiting(&mut self, record: &Record, label: &Label) -> Change {
		let Some(task_id) = record.task else {
			return Change::None;
		};
		let id = ReportRowId(task_id);
		if let Some(row) = self.row_map.get_mut(&id) {
			row.set_waiting(label.clone());
		} else {
			let sequence = self.next_sequence();
			let row = RowState::new(label.clone(), RowPhase::Waiting, sequence, record.at);
			let _inserted = self.row_map.insert(id, row);
		}
		Change::Redraw
	}

	fn summary(
		&mut self,
		duration_ms: u64,
		failed: Option<u64>,
		outcome: TaskOutcome,
		passed: u64,
		total: u64,
		shapes: LineShapes,
	) -> Change {
		self.row_map.clear();
		self.trace_map.clear();
		Change::Permanent(vec![block::summary_line(
			failed,
			outcome,
			passed,
			total,
			duration_ms,
			shapes,
		)])
	}

	fn task_finished(
		&mut self,
		record: &Record,
		run_state: &RunState,
		duration_ms: u64,
		outcome: TaskOutcome,
		shapes: LineShapes,
	) -> Change {
		if !self.config.verbose {
			return Change::None;
		}
		let Some(task_id) = record.task else {
			return Change::None;
		};
		let removed = self.trace_map.remove(&task_id).is_some();
		let Some(task) = run_state.task(task_id) else {
			return if removed {
				Change::Redraw
			} else {
				Change::None
			};
		};
		let line = layout::task_finished(
			outcome,
			task.label(),
			task.command(),
			duration_ms,
			shapes.main,
		);
		Change::Permanent(vec![ReportLine::cut(line)])
	}

	fn task_started(&mut self, record: &Record) -> Change {
		if !self.config.verbose {
			return Change::None;
		}
		let Some(task_id) = record.task else {
			return Change::None;
		};
		if !self.trace_map.contains_key(&task_id) {
			let sequence = self.next_sequence();
			let _inserted = self.trace_map.insert(task_id, sequence);
		}
		Change::Redraw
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
