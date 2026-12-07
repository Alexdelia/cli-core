use std::fs;
use std::path::{Path, PathBuf};

use ui::{Record, encode};

pub(crate) fn event_file(dir: &Path, record_list: &[Record]) -> PathBuf {
	let mut text = String::new();
	for (seq, record) in (0..).zip(record_list) {
		let numbered = Record {
			seq,
			..record.clone()
		};
		text.push_str(&encode(&numbered));
		text.push('\n');
	}
	write_event_file(dir, &text)
}

pub(crate) fn write_event_file(dir: &Path, text: &str) -> PathBuf {
	let path = dir.join("events.jsonl");
	fs::write(&path, text).unwrap();
	path
}
