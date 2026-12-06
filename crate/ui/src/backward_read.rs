use std::io::{self, Read, Seek, SeekFrom};

pub(crate) trait LogSource: Read + Seek {}

impl<T: Read + Seek> LogSource for T {}

pub(crate) fn backward_find<T>(
	reader: &mut dyn LogSource,
	block_byte_count: usize,
	byte_limit: u64,
	pick: &dyn Fn(&str) -> Option<T>,
) -> io::Result<Option<T>> {
	let block_size = u64::try_from(block_byte_count).unwrap_or(u64::MAX);
	let mut start = reader.seek(SeekFrom::End(0))?;
	let mut read_byte_count: u64 = 0;
	let mut pending = Vec::new();
	while start > 0 && read_byte_count < byte_limit {
		let size = start.min(block_size);
		start = start.saturating_sub(size);
		read_byte_count = read_byte_count.saturating_add(size);
		pending = [read_block(reader, start, size)?, pending].concat();
		let head_end = pending
			.iter()
			.position(|byte| *byte == b'\n')
			.unwrap_or(pending.len());
		let whole_from = if start == 0 {
			0
		} else {
			head_end.saturating_add(1).min(pending.len())
		};
		let found = pending
			.get(whole_from..)
			.unwrap_or_default()
			.rsplit(|byte| *byte == b'\n')
			.find_map(|line| pick(&String::from_utf8_lossy(line)));
		if found.is_some() {
			return Ok(found);
		}
		pending.truncate(head_end);
	}
	Ok(None)
}

fn read_block(reader: &mut dyn LogSource, start: u64, size: u64) -> io::Result<Vec<u8>> {
	let mut block = Vec::new();
	reader
		.seek(SeekFrom::Start(start))
		.and_then(|_| Read::take(&mut *reader, size).read_to_end(&mut block))
		.map(|_| block)
}
