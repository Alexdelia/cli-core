pub(super) fn decoded(content: &[u8]) -> Option<Vec<Vec<u8>>> {
	let mut entry_list = Vec::new();
	let mut rest = content;
	while let Some((length, tail)) = rest.split_first_chunk() {
		let byte_count = usize::try_from(u64::from_le_bytes(*length)).unwrap_or(usize::MAX);
		let (entry, next) = tail.split_at_checked(byte_count)?;
		entry_list.push(entry.to_vec());
		rest = next;
	}
	rest.is_empty().then_some(entry_list)
}

pub(super) fn encoded(entry_list: &[Vec<u8>]) -> Vec<u8> {
	let mut content = Vec::new();
	for entry in entry_list {
		let byte_count = u64::try_from(entry.len()).unwrap_or(u64::MAX);
		content.extend_from_slice(&byte_count.to_le_bytes());
		content.extend_from_slice(entry);
	}
	content
}
