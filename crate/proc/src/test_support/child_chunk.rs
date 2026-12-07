use ui::{ChildLine, Stream};

use crate::runner::ChildChunk;

pub(crate) fn child_chunk(stream: Stream, text_list: &[&str]) -> ChildChunk {
	ChildChunk {
		stream,
		line_list: text_list.iter().map(|text| ChildLine::new(*text)).collect(),
		partial: None,
	}
}

pub(crate) fn partial_chunk(stream: Stream, text: &str) -> ChildChunk {
	ChildChunk {
		stream,
		line_list: Vec::new(),
		partial: Some(ChildLine::new(text)),
	}
}
