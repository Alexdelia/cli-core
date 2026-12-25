use super::block::{LineShapes, ReportLine};
use super::detail_block;
use super::detail_window::DetailSelection;

pub(crate) fn detail_line_list(selection: &DetailSelection, shapes: LineShapes) -> Vec<ReportLine> {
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
