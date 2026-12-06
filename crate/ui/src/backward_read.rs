use std::io::{self, Read, Seek, SeekFrom};

const UTF8_CONTINUATION_TAG: u8 = 0b1000_0000;
const UTF8_TAG_MASK: u8 = 0b1100_0000;

pub(crate) trait LogSource: Read + Seek {}

impl<T: Read + Seek> LogSource for T {}

#[derive(Clone, Copy, Debug)]
pub(crate) struct BackwardRead {
	block_size: u64,
	byte_limit: usize,
	line_limit: usize,
}

impl BackwardRead {
	pub(crate) const fn new(line_limit: usize, block_size: u64, byte_limit: usize) -> Self {
		Self {
			block_size,
			byte_limit,
			line_limit,
		}
	}
}

pub(crate) fn backward_byte_list(
	reader: &mut dyn LogSource,
	backward: &BackwardRead,
) -> io::Result<Vec<u8>> {
	let end = reader.seek(SeekFrom::End(0))?;
	byte_list_before(reader, end, backward)
}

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

fn byte_list_before(
	reader: &mut dyn LogSource,
	end: u64,
	backward: &BackwardRead,
) -> io::Result<Vec<u8>> {
	let mut start = end;
	let mut block_list = Vec::new();
	let mut read_byte_count: usize = 0;
	let mut newline_count: usize = 0;
	while start > 0 && read_byte_count < backward.byte_limit && newline_count <= backward.line_limit
	{
		let size = start.min(backward.block_size);
		start = start.saturating_sub(size);
		let block = read_block(reader, start, size)?;
		newline_count = newline_count.saturating_add(newline_count_of(&block));
		read_byte_count = read_byte_count.saturating_add(block.len());
		block_list.push(block);
	}
	block_list.reverse();
	let mut byte_list = block_list.concat();
	let cut = if start > 0 {
		continuation_byte_count(&byte_list)
	} else {
		0
	};
	Ok(byte_list.split_off(cut))
}

fn continuation_byte_count(byte_list: &[u8]) -> usize {
	byte_list
		.iter()
		.take_while(|byte| **byte & UTF8_TAG_MASK == UTF8_CONTINUATION_TAG)
		.count()
}

fn newline_count_of(block: &[u8]) -> usize {
	block.split(|byte| *byte == b'\n').count().saturating_sub(1)
}

fn read_block(reader: &mut dyn LogSource, start: u64, size: u64) -> io::Result<Vec<u8>> {
	let mut block = Vec::new();
	reader
		.seek(SeekFrom::Start(start))
		.and_then(|_| Read::take(&mut *reader, size).read_to_end(&mut block))
		.map(|_| block)
}
