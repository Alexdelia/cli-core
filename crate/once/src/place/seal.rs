use super::bounded_read::READ_LIMIT;
use crate::ContentHash;

pub(crate) const CONTENT_LIMIT: usize = READ_LIMIT.saturating_sub(ContentHash::BYTE_COUNT);

pub(crate) fn sealed(content: &[u8]) -> Vec<u8> {
	[&ContentHash::of(content).to_byte_array(), content].concat()
}

pub(crate) fn unsealed(byte_list: &[u8]) -> Option<&[u8]> {
	let (hash, content) = byte_list.split_first_chunk()?;
	(ContentHash::from_byte_array(*hash) == ContentHash::of(content)).then_some(content)
}
