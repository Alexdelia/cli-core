use std::collections::VecDeque;

use super::failure_tail::FailureTail;
use crate::shown_group::ShownGroup;
use crate::shown_span::ShownSpan;
use crate::shown_text::ShownText;
use crate::styled_line::StyledLine;

pub(super) const TAIL_BYTE_LIMIT: usize = 0x0010_0000;
pub(super) const TAIL_LINE_LIMIT: usize = 500;

#[derive(Clone, Debug, Default)]
pub(super) struct RecentLine {
	byte_count: usize,
	line_list: VecDeque<(StyledLine, usize)>,
}

impl RecentLine {
	pub(super) fn failure_tail(&self, total: u64) -> FailureTail {
		let line_list = self.line_list.iter().map(|entry| entry.0.clone()).collect();
		FailureTail::new(line_list, total)
	}

	pub(super) fn last(&self, count: usize) -> Vec<&StyledLine> {
		let skipped = self.line_list.len().saturating_sub(count);
		self.line_list
			.iter()
			.skip(skipped)
			.map(|entry| &entry.0)
			.collect()
	}

	pub(super) fn new() -> Self {
		Self::default()
	}

	pub(super) fn push(&mut self, text: ShownText) {
		let size = text_byte_count(&text);
		let (kept, kept_size) = if size > TAIL_BYTE_LIMIT {
			cut_text(text, size)
		} else {
			(text, size)
		};
		self.line_list
			.push_back((StyledLine::child(kept), kept_size));
		self.byte_count = self.byte_count.saturating_add(kept_size);
		while self.line_list.len() > TAIL_LINE_LIMIT || self.byte_count > TAIL_BYTE_LIMIT {
			let dropped = self.line_list.pop_front().map_or(0, |entry| entry.1);
			self.byte_count = self.byte_count.saturating_sub(dropped);
		}
	}
}

fn text_byte_count(text: &ShownText) -> usize {
	text.group_list()
		.iter()
		.map(|group| byte_count(group.span_list()))
		.sum()
}

pub(super) fn byte_count(span_list: &[ShownSpan]) -> usize {
	span_list.iter().map(|span| span.text().len()).sum()
}

fn cut_text(text: ShownText, size: usize) -> (ShownText, usize) {
	let span_list = text
		.into_group_list()
		.into_iter()
		.flat_map(ShownGroup::into_span_list)
		.collect();
	let kept_list = last_mebibyte(span_list, size);
	let kept_size = byte_count(&kept_list);
	(ShownText::child(kept_list), kept_size)
}

pub(super) fn last_mebibyte(span_list: Vec<ShownSpan>, size: usize) -> Vec<ShownSpan> {
	let mut excess = size.saturating_sub(TAIL_BYTE_LIMIT);
	let mut kept_list = Vec::new();
	for span in span_list {
		let length = span.text().len();
		if excess >= length {
			excess = excess.saturating_sub(length);
		} else {
			let cut = (excess..=length)
				.find(|&index| span.text().is_char_boundary(index))
				.unwrap_or_default();
			let kept = span.text().get(cut..).unwrap_or_default().to_owned();
			kept_list.push(span.with_text(kept));
			excess = 0;
		}
	}
	kept_list
}
