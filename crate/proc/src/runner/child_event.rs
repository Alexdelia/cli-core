use ui::{ChildExit, ChildLine, Stream};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChildChunk {
	pub line_list: Vec<ChildLine>,
	pub partial: Option<ChildLine>,
	pub stream: Stream,
}

impl ChildChunk {
	pub(crate) fn byte_len(&self) -> usize {
		self.line_list
			.iter()
			.chain(&self.partial)
			.map(|line| line.as_bytes().len().saturating_add(size_of::<ChildLine>()))
			.sum::<usize>()
			.max(1)
	}

	pub(crate) fn terminated_byte_list(&self) -> Vec<u8> {
		let mut byte_list = Vec::new();
		for line in &self.line_list {
			byte_list.extend_from_slice(line.as_bytes());
			byte_list.push(b'\n');
		}
		byte_list
	}
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChildEvent {
	Bytes { byte_list: Vec<u8>, stream: Stream },
	Chunk(ChildChunk),
	Exited(Option<ChildExit>),
	Raw(Vec<u8>),
	ReadFailed { message: String, stream: Stream },
}
