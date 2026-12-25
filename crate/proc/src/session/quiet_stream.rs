use ui::ChildLine;

pub(super) struct QuietStream {
	byte_list: Vec<u8>,
	cut: bool,
	line: ChildLine,
	line_start: usize,
}

impl QuietStream {
	pub(super) fn end(&mut self, line_read: &dyn Fn(&ChildLine)) {
		let end = self.byte_list.len();
		if !self.cut && self.line_start < end {
			self.report(end, line_read);
		}
	}

	pub(super) fn into_byte_list(self) -> Vec<u8> {
		self.byte_list
	}

	pub(super) fn keep(
		&mut self,
		read: &[u8],
		limit: usize,
		line_read: &dyn Fn(&ChildLine),
	) -> bool {
		let before = self.byte_list.len();
		let kept = read.get(..limit.saturating_sub(before)).unwrap_or(read);
		self.byte_list.extend_from_slice(kept);
		self.cut |= kept.len() < read.len();
		let line_end_list = kept
			.iter()
			.enumerate()
			.filter_map(|(index, byte)| (*byte == b'\n').then_some(index))
			.map(|index| before.saturating_add(index));
		for line_end in line_end_list {
			self.report(line_end, line_read);
		}
		!self.cut
	}

	pub(super) fn new() -> Self {
		Self {
			byte_list: Vec::new(),
			cut: false,
			line: ChildLine::new(Vec::new()),
			line_start: 0,
		}
	}

	fn report(&mut self, line_end: usize, line_read: &dyn Fn(&ChildLine)) {
		let line = self
			.byte_list
			.get(self.line_start..line_end)
			.unwrap_or_default();
		self.line.refill(line);
		self.line_start = line_end.saturating_add(1);
		line_read(&self.line);
	}
}
