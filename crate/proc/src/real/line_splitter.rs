use std::mem;
use std::ops::Range;

use ui::ChildLine;

#[derive(Default)]
pub(super) struct LineSplitter {
	segment: Range<usize>,
	tail_start: Option<usize>,
	unterminated: Vec<u8>,
}

impl LineSplitter {
	pub(super) fn finish(&mut self) -> Option<ChildLine> {
		self.forget_segment();
		(!self.unterminated.is_empty()).then(|| ChildLine::new(mem::take(&mut self.unterminated)))
	}

	const fn forget_segment(&mut self) {
		self.segment = 0..0;
		self.tail_start = None;
	}

	pub(super) fn live_segment(&self) -> Option<&[u8]> {
		let tail_start = self.tail_start?;
		self.unterminated
			.get(tail_start..)
			.filter(|tail| !tail.is_empty())
			.or_else(|| self.unterminated.get(self.segment.clone()))
	}

	pub(super) fn push(&mut self, byte_list: &[u8]) -> Vec<ChildLine> {
		let mut piece_list = byte_list.split(|byte| *byte == b'\n');
		let last = piece_list.next_back().unwrap_or_default();
		let line_list: Vec<ChildLine> = piece_list
			.map(|piece| {
				let mut line = mem::take(&mut self.unterminated);
				line.extend_from_slice(piece);
				ChildLine::new(line)
			})
			.collect();
		if !line_list.is_empty() {
			self.forget_segment();
		}
		self.track_segment(last);
		self.unterminated.extend_from_slice(last);
		line_list
	}

	fn track_segment(&mut self, piece: &[u8]) {
		let base = self.unterminated.len();
		let carriage_return_list = piece
			.iter()
			.enumerate()
			.filter_map(|(index, byte)| (*byte == b'\r').then_some(index));
		for index in carriage_return_list {
			let carriage_return = base.saturating_add(index);
			let start = self.tail_start.unwrap_or_default();
			if carriage_return > start {
				self.segment = start..carriage_return;
			}
			self.tail_start = Some(carriage_return.saturating_add(1));
		}
	}
}
