use ui::{ChildExit, ChildLine, Stream};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChildChunk {
	pub line_list: Vec<ChildLine>,
	pub partial: Option<ChildLine>,
	pub stream: Stream,
}

#[cfg(test)]
impl ChildChunk {
	pub(crate) fn byte_len(&self) -> usize {
		self.line_list
			.iter()
			.chain(&self.partial)
			.map(|line| line.as_bytes().len().saturating_add(size_of::<ChildLine>()))
			.sum::<usize>()
			.max(1)
	}
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChildEvent {
	Chunk(ChildChunk),
	Exited(Option<ChildExit>),
	Raw(Vec<u8>),
	ReadFailed { message: String, stream: Stream },
}
