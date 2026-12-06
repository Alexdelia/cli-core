use std::fs::OpenOptions;
use std::io::{self, Write as _};
use std::path::Path;

use jiff::Timestamp;

use crate::backward_read::{BackwardRead, backward_byte_list};
use crate::event::{Event, Record, decode, encode_line_into};
use crate::run_file_name::EVENT_FILE_NAME;

const LAST_LINE: BackwardRead = BackwardRead::new(1, 4 * 1024, 64 * 1024);

pub fn record_appended(run_dir: &Path, at: Timestamp, event: Event) -> io::Result<()> {
	let mut file = OpenOptions::new()
		.read(true)
		.append(true)
		.open(run_dir.join(EVENT_FILE_NAME))?;
	let last_seq = backward_byte_list(&mut file, &LAST_LINE)
		.and_then(|byte_list| seq_of_last_line(&byte_list))?;
	let seq = last_seq.saturating_add(1);
	let mut line = Vec::new();
	encode_line_into(
		&Record {
			at,
			event,
			seq,
			task: None,
		},
		&mut line,
	);
	file.write_all(&line)
}

fn seq_of_last_line(byte_list: &[u8]) -> io::Result<u64> {
	String::from_utf8_lossy(byte_list)
		.split_terminator('\n')
		.next_back()
		.and_then(|line| decode(line).ok())
		.map(|record| record.seq)
		.ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))
}
