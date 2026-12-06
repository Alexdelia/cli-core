use std::fs::{File, OpenOptions};
use std::io;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use rustix::fs::OFlags;

use crate::run_file_name::RUN_LOCK;

const PRIVATE_FILE_MODE: u32 = 0o600;

#[derive(Debug)]
pub(super) struct RunLock {
	_file: File,
}

impl RunLock {
	pub(super) fn hold(run_dir: &Path) -> io::Result<Self> {
		let file = OpenOptions::new()
			.read(true)
			.write(true)
			.create_new(true)
			.mode(PRIVATE_FILE_MODE)
			.custom_flags(OFlags::NOFOLLOW.bits().cast_signed())
			.open(run_dir.join(RUN_LOCK))?;
		file.lock().map(|()| Self { _file: file })
	}
}
