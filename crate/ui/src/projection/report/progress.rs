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
