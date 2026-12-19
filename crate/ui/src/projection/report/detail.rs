use std::collections::HashMap;

use super::block::{LineShapes, ReportLine};
use super::detail_block;
use super::detail_window::DetailWindow;
use super::row::RowState;
use super::state::Change;
use crate::event::{Record, ReportRowId};
use crate::report::{ReportConfig, ReportDetailBlock};

pub(crate) fn attach(
	row_map: &mut HashMap<ReportRowId, RowState>,
	record: &Record,
	block: ReportDetailBlock,
) -> Change {
	let Some(task_id) = record.task else {
		return Change::None;
	};
	let Some(row) = row_map.get_mut(&ReportRowId(task_id)) else {
		return Change::None;
	};
	row.attach_detail(block);
	Change::None
}

pub(crate) fn detail_line_list(
	block_list: &[ReportDetailBlock],
	config: ReportConfig,
	shapes: LineShapes,
) -> Vec<ReportLine> {
	let selection = DetailWindow::new(config).select(block_list);
	let mut line_list = Vec::new();
	for block in &selection.block_list {
		line_list.extend(detail_block::block_line_list(block, shapes));
	}
	if selection.hidden_block_count > 0 {
		line_list.extend(detail_block::hidden_block_line_list(
			selection.hidden_block_count,
			shapes,
		));
	}
	line_list
}
