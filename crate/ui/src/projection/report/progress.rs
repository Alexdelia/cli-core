use std::collections::HashMap;

use super::row::RowState;
use super::state::Change;
use crate::event::{Record, ReportRowId};
use crate::report::{ReportProgress, ReportProgressRow};
use crate::resource::Label;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ProgressLine {
	Active(ReportProgressRow),
	Total {
		label: Label,
		progress: ReportProgress,
	},
	Wait(ReportProgressRow),
}

pub(crate) fn attach(
	row_map: &mut HashMap<ReportRowId, RowState>,
	record: &Record,
	progress: ReportProgress,
) -> Change {
	let Some(task_id) = record.task else {
		return Change::None;
	};
	let Some(row) = row_map.get_mut(&ReportRowId(task_id)) else {
		return Change::None;
	};
	row.attach_progress(progress);
	Change::Redraw
}

pub(crate) fn line_list(label: &Label, progress: &ReportProgress) -> Vec<ProgressLine> {
	let mut line_list = vec![ProgressLine::Total {
		label: label.clone(),
		progress: progress.clone(),
	}];
	line_list.extend(
		progress
			.active_row_list
			.iter()
			.cloned()
			.map(ProgressLine::Active),
	);
	line_list.extend(
		progress
			.wait_row_list
			.iter()
			.cloned()
			.map(ProgressLine::Wait),
	);
	line_list
}
