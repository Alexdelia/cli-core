use std::ffi::OsStr;
use std::fs::File;
use std::io::Read as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

const HEAD_LIMIT: u64 = 256;
const SCRIPT_MARK: &[u8] = b"#!";

pub(super) fn missing_interpreter(program: &Path) -> Option<PathBuf> {
	head(program)
		.as_deref()
		.and_then(interpreter)
		.filter(|path| !path.exists())
}

fn head(program: &Path) -> Option<Vec<u8>> {
	let mut byte_list = Vec::new();
	File::open(program)
		.and_then(|file| file.take(HEAD_LIMIT).read_to_end(&mut byte_list))
		.ok()
		.map(|_| byte_list)
}

fn interpreter(head: &[u8]) -> Option<PathBuf> {
	head.strip_prefix(SCRIPT_MARK)
		.and_then(|after_mark| after_mark.split(|byte| *byte == b'\n').next())
		.and_then(|first_line| {
			first_line
				.split(|byte| matches!(byte, b' ' | b'\t'))
				.find(|word| !word.is_empty())
		})
		.map(|word| PathBuf::from(OsStr::from_bytes(word)))
}
