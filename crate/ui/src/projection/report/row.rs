use std::path::PathBuf;
use std::time::Duration;

use jiff::Timestamp;

use super::notice::diagnostic_standing;
use crate::event::Notice;
use crate::fragment::Fragment;
use crate::report::{ReportDetailBlock, ReportProgress};
use crate::resource::Label;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoticeKind {
	Error,
	Warn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowPhase {
	Running,
	Waiting,
}

#[derive(Clone, Debug)]
pub(crate) struct RunnerNotice {
	pub kind: NoticeKind,
	pub notice: Notice,
}

#[derive(Clone, Debug)]
pub(crate) struct RowState {
	detail_list: Vec<ReportDetailBlock>,
	failing: Vec<Notice>,
	info_list: Vec<Vec<Fragment>>,
	label: Label,
	phase: RowPhase,
	pointer: Option<PathBuf>,
	progress: Option<ReportProgress>,
	runner: Vec<RunnerNotice>,
	sequence: u64,
	started_at: Timestamp,
	untouched: Vec<Notice>,
}

impl RowState {
	pub(crate) fn attach_detail(&mut self, block: ReportDetailBlock) {
		self.detail_list.push(block);
	}

	pub(crate) fn attach_error(&mut self, notice: Notice) {
		self.attach_notice(NoticeKind::Error, notice);
	}

	pub(crate) fn attach_info(&mut self, fragment_list: Vec<Fragment>) {
		self.info_list.push(fragment_list);
	}

	fn attach_notice(&mut self, kind: NoticeKind, notice: Notice) {
		match diagnostic_standing(&notice) {
			Some(false) => self.failing.push(notice),
			Some(true) => self.untouched.push(notice),
			None => self.runner.push(RunnerNotice { kind, notice }),
		}
	}

	pub(crate) fn attach_pointer(&mut self, path: PathBuf) {
		self.pointer = Some(path);
	}

	pub(crate) fn attach_progress(&mut self, progress: ReportProgress) {
		self.progress = Some(progress);
	}

	pub(crate) fn attach_warn(&mut self, notice: Notice) {
		self.attach_notice(NoticeKind::Warn, notice);
	}

	pub(crate) fn detail_list(&self) -> &[ReportDetailBlock] {
		&self.detail_list
	}

	pub(crate) fn elapsed(&self, at: Timestamp) -> Duration {
		Duration::try_from(at.duration_since(self.started_at)).unwrap_or_default()
	}

	pub(crate) fn enter(&mut self, phase: RowPhase, label: Label, at: Timestamp) {
		self.label = label;
		self.phase = phase;
		self.started_at = at;
	}

	pub(crate) fn failing(&self) -> &[Notice] {
		&self.failing
	}

	pub(crate) fn info_list(&self) -> &[Vec<Fragment>] {
		&self.info_list
	}

	pub(crate) const fn label(&self) -> &Label {
		&self.label
	}

	pub(crate) const fn new(
		label: Label,
		phase: RowPhase,
		sequence: u64,
		started_at: Timestamp,
	) -> Self {
		Self {
			detail_list: Vec::new(),
			failing: Vec::new(),
			info_list: Vec::new(),
			label,
			phase,
			pointer: None,
			progress: None,
			runner: Vec::new(),
			sequence,
			started_at,
			untouched: Vec::new(),
		}
	}

	pub(crate) const fn phase(&self) -> RowPhase {
		self.phase
	}

	pub(crate) const fn pointer(&self) -> Option<&PathBuf> {
		self.pointer.as_ref()
	}

	pub(crate) const fn progress(&self) -> Option<&ReportProgress> {
		self.progress.as_ref()
	}

	pub(crate) fn runner(&self) -> &[RunnerNotice] {
		&self.runner
	}

	pub(crate) const fn sequence(&self) -> u64 {
		self.sequence
	}

	pub(crate) const fn started_at(&self) -> Timestamp {
		self.started_at
	}

	pub(crate) fn untouched(&self) -> &[Notice] {
		&self.untouched
	}
}
