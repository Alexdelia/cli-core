use std::ffi::OsStr;
use std::path::Path;

use ui::{Label, label};

pub(crate) fn label_from_program(program: &OsStr) -> Label {
	let name = Path::new(program)
		.file_name()
		.unwrap_or_default()
		.to_string_lossy()
		.to_lowercase();
	let mapped: String = name
		.chars()
		.map(|character| if is_kept(character) { character } else { '-' })
		.collect();
	Label::parse(mapped.trim_start_matches(|character| !is_head(character)))
		.unwrap_or(label!("exec"))
}

const fn is_head(character: char) -> bool {
	character.is_ascii_lowercase() || character.is_ascii_digit()
}

const fn is_kept(character: char) -> bool {
	is_head(character) || matches!(character, '.' | '_' | ':' | '-')
}
