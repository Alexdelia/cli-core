use super::TaskState;
use super::final_line::FinalLine;
use super::standing::Standing;
use crate::event::Notice;
use crate::layout::{self, LineShape};
use crate::prose;
use crate::resource::{self, word};

const SHOWN_MAX: usize = 20;

pub(super) fn diagnostic_block(
	task: &TaskState,
	failed: bool,
	shape: LineShape,
	diagnostic_shape: LineShape,
) -> Vec<FinalLine> {
	let hold = task.diagnostic_hold();
	let failing = hold.notice_list(Standing::Failing);
	let untouched = hold.notice_list(Standing::Untouched);
	let room = SHOWN_MAX.saturating_sub(failing.len());
	let hidden = failing
		.len()
		.saturating_add(untouched.len())
		.saturating_sub(SHOWN_MAX);
	let mut line_list = Vec::new();
	if failed {
		line_list.push(FinalLine::cut(layout::task_head(
			task.label(),
			task.command(),
			shape,
		)));
	}
	for notice in failing.into_iter().take(SHOWN_MAX) {
		line_list.extend(FinalLine::diagnostic_list(layout::error(
			notice,
			diagnostic_shape,
		)));
	}
	line_list.extend(untouched_line_list(&untouched, room, diagnostic_shape));
	if hidden > 0 {
		line_list.extend(more_line_list(hidden, diagnostic_shape));
	}
	for fragment_list in hold.info_list() {
		line_list.push(FinalLine::whole(layout::info(fragment_list, shape)));
	}
	line_list
}

fn untouched_line_list(untouched: &[&Notice], room: usize, shape: LineShape) -> Vec<FinalLine> {
	let shown_list: Vec<&Notice> = untouched.iter().copied().take(room).collect();
	if shown_list.is_empty() {
		return Vec::new();
	}
	let header = Notice::from(prose!("{}", word::not_touched_by_this_branch()));
	let mut line_list = FinalLine::diagnostic_list(layout::warn(&header, shape));
	for notice in shown_list {
		line_list.extend(FinalLine::diagnostic_list(layout::warn(notice, shape)));
	}
	line_list
}

fn more_line_list(hidden: usize, shape: LineShape) -> Vec<FinalLine> {
	let count = u64::try_from(hidden).unwrap_or_default();
	let more = Notice::from(prose!("+{} {}", resource::number(count), word::more()));
	FinalLine::diagnostic_list(layout::warn(&more, shape))
}
