use std::path::{Path, PathBuf};

const MAX_CHAR_LEN: usize = 4;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct PathPrefix {
	prefix: String,
	replacement: &'static str,
}

impl PathPrefix {
	pub(super) fn new(path: &Path, replacement: &'static str) -> Option<Self> {
		let normal: PathBuf = path.components().collect();
		normal.parent().is_some().then(|| Self {
			prefix: normal.to_string_lossy().into_owned(),
			replacement,
		})
	}

	pub(super) const fn prefix_len(&self) -> usize {
		self.prefix.len()
	}

	pub(super) fn replace(&self, byte_list: &[u8]) -> Vec<u8> {
		let prefix = self.prefix.as_bytes();
		let mut redacted = Vec::with_capacity(byte_list.len());
		let mut kept = 0;
		let mut searched = 0;
		while let Some(found) = find(tail(byte_list, searched), prefix) {
			let start = searched.saturating_add(found);
			let end = start.saturating_add(prefix.len());
			if starts_path(head(byte_list, start)) && ends_component(tail(byte_list, end)) {
				redacted.extend_from_slice(middle(byte_list, kept, start));
				redacted.extend_from_slice(self.replacement.as_bytes());
				kept = end;
			}
			searched = end;
		}
		redacted.extend_from_slice(tail(byte_list, kept));
		redacted
	}
}

fn head(byte_list: &[u8], end: usize) -> &[u8] {
	byte_list.get(..end).unwrap_or_default()
}

fn tail(byte_list: &[u8], start: usize) -> &[u8] {
	byte_list.get(start..).unwrap_or_default()
}

fn middle(byte_list: &[u8], start: usize, end: usize) -> &[u8] {
	byte_list.get(start..end).unwrap_or_default()
}

fn find(byte_list: &[u8], prefix: &[u8]) -> Option<usize> {
	byte_list
		.windows(prefix.len())
		.position(|window| window == prefix)
}

fn starts_path(preceding: &[u8]) -> bool {
	let kept = preceding
		.iter()
		.rposition(|byte| *byte != b'/')
		.map_or(0, |last| last.saturating_add(1));
	!last_char(head(preceding, kept)).is_some_and(is_name_char)
}

fn ends_component(following: &[u8]) -> bool {
	!first_char(following).is_some_and(is_name_char)
}

fn last_char(byte_list: &[u8]) -> Option<char> {
	let last = tail(byte_list, byte_list.len().saturating_sub(MAX_CHAR_LEN));
	let chunk = last
		.utf8_chunks()
		.last()
		.filter(|chunk| chunk.invalid().is_empty())?;
	chunk.valid().chars().next_back()
}

fn first_char(byte_list: &[u8]) -> Option<char> {
	let chunk = head(byte_list, byte_list.len().min(MAX_CHAR_LEN))
		.utf8_chunks()
		.next()?;
	chunk.valid().chars().next()
}

fn is_name_char(character: char) -> bool {
	character.is_alphanumeric() || matches!(character, '.' | '_' | '-')
}
