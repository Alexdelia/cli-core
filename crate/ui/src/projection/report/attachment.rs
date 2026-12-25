use std::path::{Path, PathBuf};

use super::block::{LineShapes, ReportLine};
use super::notice_line::notice_line_list;
use super::row::{NoticeKind, RowState};
use super::state::{Change, ReportState};
use crate::event::{Notice, Record, ReportRowId};
use crate::fragment::Fragment;
use crate::layout;
use crate::report::{ReportDetailBlock, ReportProgress};

fn attached_notice(
	state: &mut ReportState,
	record: &Record,
	kind: NoticeKind,
	notice: Notice,
	shapes: LineShapes,
) -> Change {
	let Some(row) = row_of(state, record) else {
		return Change::Permanent(notice_line_list(kind, &notice, shapes));
	};
	match kind {
		NoticeKind::Error => row.attach_error(notice),
		NoticeKind::Warn => row.attach_warn(notice),
	}
	Change::None
}

pub(crate) fn detail(state: &mut ReportState, id: ReportRowId, block: ReportDetailBlock) -> Change {
	if let Some(row) = state.row_map.get_mut(&id) {
		row.attach_detail(block);
	}
	Change::None
}

pub(crate) fn error(
	state: &mut ReportState,
	record: &Record,
	notice: Notice,
	shapes: LineShapes,
) -> Change {
	attached_notice(state, record, NoticeKind::Error, notice, shapes)
}

pub(crate) fn info(
	state: &mut ReportState,
	record: &Record,
	fragment_list: Vec<Fragment>,
	shapes: LineShapes,
) -> Change {
	if let Some(row) = row_of(state, record) {
		row.attach_info(fragment_list);
		return Change::None;
	}
	if !state.config.verbose {
		return Change::None;
	}
	Change::Permanent(vec![ReportLine::whole(layout::info(
		&fragment_list,
		shapes.main,
	))])
}

pub(crate) fn pointer(
	state: &mut ReportState,
	record: &Record,
	path: &str,
	shapes: LineShapes,
) -> Change {
	if let Some(row) = row_of(state, record) {
		row.attach_pointer(PathBuf::from(path));
		return Change::None;
	}
	Change::Permanent(vec![ReportLine::whole(layout::report_log_pointer(
		Path::new(path),
		shapes.main,
	))])
}

pub(crate) fn progress(
	state: &mut ReportState,
	id: ReportRowId,
	progress: ReportProgress,
) -> Change {
	state.row_map.get_mut(&id).map_or(Change::None, |row| {
		row.attach_progress(progress);
		Change::Refresh
	})
}

fn row_of<'state>(state: &'state mut ReportState, record: &Record) -> Option<&'state mut RowState> {
	let id = record.task?;
	state.row_map.get_mut(&ReportRowId(id))
}

pub(crate) fn warn(
	state: &mut ReportState,
	record: &Record,
	notice: Notice,
	shapes: LineShapes,
) -> Change {
	attached_notice(state, record, NoticeKind::Warn, notice, shapes)
}
