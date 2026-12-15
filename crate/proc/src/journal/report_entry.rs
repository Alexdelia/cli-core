use std::path::PathBuf;
use std::time::Duration;

use jiff::Timestamp;
use ui::{EventLog, Label, ReportOutcome, ReportRowId};

use super::latch::Latch;

pub(super) enum ReportEntry {
	LogPointer {
		at: Timestamp,
		id: ReportRowId,
		path: PathBuf,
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
}

impl ReportEntry {
	pub(super) fn apply(self, log: &mut EventLog<'_>, latch: &mut Latch) {
		match self {
			Self::LogPointer { at, id, path } => {
				latch.observe(log.report_log_pointer(at, id, &path));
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
		}
	}
}
