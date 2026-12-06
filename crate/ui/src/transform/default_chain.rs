use super::carriage_return::last_segment;
use super::escape_scan::token_list;
use crate::sgr::ChildStyle;
use crate::shown_text::ShownText;

pub(super) fn run(text: &ShownText, start: ChildStyle) -> (Option<ShownText>, ChildStyle) {
	let source = text.text();
	last_segment(token_list(source.trim_end_matches('\n')), start)
}
