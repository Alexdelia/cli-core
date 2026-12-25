use std::io::{self, Write as _};
use std::path::Path;

use tempfile::Builder;

pub(crate) const TEMPORARY_PREFIX: &str = ".temporary-";

pub(crate) fn replace(dir: &Path, path: &Path, byte_list: &[u8]) -> io::Result<()> {
	let temporary = Builder::new().prefix(TEMPORARY_PREFIX).tempfile_in(dir)?;
	temporary
		.as_file()
		.write_all(byte_list)
		.map_or_else(Err, |()| {
			temporary.persist(path).map(drop).map_err(io::Error::from)
		})
}
