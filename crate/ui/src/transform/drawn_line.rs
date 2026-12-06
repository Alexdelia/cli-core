use std::mem;

use super::child_span::ChildSpan;
use crate::sgr::ChildStyle;
use crate::shown_text::ShownText;

#[derive(Debug, Default)]
pub(super) struct DrawnLine {
	cursor_back: usize,
	erased: bool,
	kept: Vec<ChildSpan>,
	segment: Vec<ChildSpan>,
	segment_char_count: usize,
}

impl DrawnLine {
	pub(super) const fn back(&mut self) {
		if self.cursor_back < self.segment_char_count {
			self.cursor_back = self.cursor_back.saturating_add(1);
		}
	}

	pub(super) fn end_segment(&mut self) {
		if !self.segment.is_empty() {
			self.kept = mem::take(&mut self.segment);
		}
		self.segment_char_count = 0;
		self.cursor_back = 0;
	}

	pub(super) fn erase(&mut self) {
		self.erased |= visible(&self.kept) || visible(&self.segment);
		self.kept.clear();
		self.segment.clear();
		self.segment_char_count = 0;
		self.cursor_back = 0;
	}

	pub(super) fn erase_to_line_end(&mut self) {
		if self.segment.is_empty() {
			self.erase();
		}
	}

	pub(super) fn into_text(mut self) -> Option<ShownText> {
		self.end_segment();
		(!self.erased || visible(&self.kept))
			.then(|| ShownText::child(self.kept.into_iter().map(ChildSpan::into_shown).collect()))
	}

	pub(super) fn write(&mut self, style: ChildStyle, text: String) {
		let written = text.chars().count();
		let tail = split_off_tail(&mut self.segment, self.cursor_back);
		self.segment.push(ChildSpan::new(style, text));
		self.segment.extend(drop_head(tail, written));
		self.segment_char_count = self
			.segment_char_count
			.saturating_add(written.saturating_sub(self.cursor_back));
		self.cursor_back = self.cursor_back.saturating_sub(written);
	}
}

fn visible(span_list: &[ChildSpan]) -> bool {
	span_list.iter().any(ChildSpan::is_visible)
}

fn split_off_tail(segment: &mut Vec<ChildSpan>, char_count: usize) -> Vec<ChildSpan> {
	let mut tail = Vec::new();
	let mut left = char_count;
	while left > 0
		&& let Some(mut span) = segment.pop()
	{
		let (walked, start) = span.last_char_start(left);
		left = left.saturating_sub(walked);
		if start > 0 {
			tail.push(span.split_off(start));
			segment.push(span);
		} else {
			tail.push(span);
		}
	}
	tail.reverse();
	tail
}

fn drop_head(tail: Vec<ChildSpan>, char_count: usize) -> impl Iterator<Item = ChildSpan> {
	let mut left = char_count;
	tail.into_iter().filter_map(move |span| {
		if left == 0 {
			return Some(span);
		}
		match span.without_head(left) {
			Ok(kept) => {
				left = 0;
				Some(kept)
			}
			Err(remaining) => {
				left = remaining;
				None
			}
		}
	})
}
