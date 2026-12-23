use std::path::PathBuf;
use std::time::Duration;

use jiff::Timestamp;
use ui::{EventLog, Label, ReportDetailBlock, ReportOutcome, ReportProgress, ReportRowId};

use super::latch::Latch;

pub(super) enum ReportEntry {
	Detail {
		at: Timestamp,
		block: Box<ReportDetailBlock>,
		id: ReportRowId,
	},
	LogPointer {
		at: Timestamp,
		id: ReportRowId,
		path: PathBuf,
	},
	Progress {
		at: Timestamp,
		id: ReportRowId,
		progress: Box<ReportProgress>,
	},
	RowFinished {
		at: Timestamp,
		duration: Duration,
		id: ReportRowId,
		outcome: ReportOutcome,
	},
	RowStarted {
		at: Timestamp,
		id: ReportRowId,
		label: Label,
	},
	RowWaiting {
		at: Timestamp,
		id: ReportRowId,
		label: Label,
	},
	SettleLive,
}

impl ReportEntry {
	pub(super) fn apply(self, log: &mut EventLog<'_>, latch: &mut Latch) {
		match self {
			Self::Detail { at, block, id } => {
				latch.observe(log.report_detail(at, id, *block));
			}
			Self::LogPointer { at, id, path } => {
				latch.observe(log.report_log_pointer(at, id, &path));
			}
			Self::Progress { at, id, progress } => {
				latch.observe(log.report_progress(at, id, *progress));
			}
			Self::RowFinished {
				at,
				duration,
				id,
				outcome,
			} => latch.observe(log.report_finished(at, id, outcome, duration)),
			Self::RowStarted { at, id, label } => {
				latch.observe(log.report_started(at, id, label));
			}
			Self::RowWaiting { at, id, label } => {
				latch.observe(log.report_waiting(at, id, label));
			}
			Self::SettleLive => latch.observe(log.settle_live()),
		}
	}
}
