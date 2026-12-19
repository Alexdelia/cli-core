use super::block::{LineShapes, ReportLine};
use super::detail_window::DetailBlockSelection;
use crate::event::Notice;
use crate::layout;
use crate::prose;
use crate::resource;

fn hidden_line_notice(hidden: usize) -> Notice {
	let count = u64::try_from(hidden).unwrap_or(u64::MAX);
	Notice::from(prose!("+{} more lines", resource::number(count)))
}

fn hidden_block_notice(hidden: usize) -> Notice {
	let count = u64::try_from(hidden).unwrap_or(u64::MAX);
	Notice::from(prose!("+{} more failing tests", resource::number(count)))
}

pub(crate) fn block_line_list(
	selection: &DetailBlockSelection,
	shapes: LineShapes,
) -> Vec<ReportLine> {
	let mut line_list = vec![ReportLine::diagnostic(layout::report_detail_header(
		&selection.block_header,
		shapes.diagnostic,
	))];
	if let Some(location) = selection.block_location.as_deref() {
		line_list.push(ReportLine::diagnostic(layout::report_detail_location(
			location,
			shapes.diagnostic,
		)));
	}
	for fragment_list in &selection.shown_line_list {
		line_list.push(ReportLine::diagnostic(layout::report_detail_content(
			fragment_list,
			shapes.diagnostic,
		)));
	}
	if selection.hidden_line_count > 0 {
		let notice = hidden_line_notice(selection.hidden_line_count);
		line_list.extend(
			layout::error(&notice, shapes.diagnostic)
				.into_iter()
				.map(ReportLine::diagnostic),
		);
	}
	line_list
}

pub(crate) fn hidden_block_line_list(hidden: usize, shapes: LineShapes) -> Vec<ReportLine> {
	let notice = hidden_block_notice(hidden);
	layout::error(&notice, shapes.diagnostic)
		.into_iter()
		.map(ReportLine::diagnostic)
		.collect()
}
