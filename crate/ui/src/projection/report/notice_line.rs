use super::block::{LineShapes, ReportLine};
use super::row::{NoticeKind, RunnerNotice};
use crate::event::Notice;
use crate::layout;

pub(crate) fn notice_line_list(
	kind: NoticeKind,
	notice: &Notice,
	shapes: LineShapes,
) -> Vec<ReportLine> {
	let line_list = match kind {
		NoticeKind::Error => layout::error(notice, shapes.diagnostic),
		NoticeKind::Warn => layout::warn(notice, shapes.diagnostic),
	};
	line_list.into_iter().map(ReportLine::diagnostic).collect()
}

pub(crate) fn runner_line_list(
	runner_list: &[RunnerNotice],
	shapes: LineShapes,
) -> Vec<ReportLine> {
	runner_list
		.iter()
		.flat_map(|runner| notice_line_list(runner.kind, &runner.notice, shapes))
		.collect()
}
