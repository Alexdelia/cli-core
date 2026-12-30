use std::fs::File;
use std::io::{self, Read as _};

pub(crate) const READ_LIMIT: usize = 0x1000_0000;

pub(crate) fn read_bounded(file: &File) -> io::Result<Option<Vec<u8>>> {
	file.metadata().map_or_else(Err, |metadata| {
		let byte_count = usize::try_from(metadata.len()).unwrap_or(usize::MAX);
		if byte_count > READ_LIMIT {
			return Ok(None);
		}
		let mut byte_list = Vec::with_capacity(byte_count);
		file.take(metadata.len())
			.read_to_end(&mut byte_list)
			.map(|_| Some(byte_list))
	})
}
