use std::io;
use std::path::Path;

use rustix::fs::{Access, Mode, OFlags, access, open};

pub(crate) fn check_directory(cwd: &Path) -> io::Result<()> {
	open(
		cwd,
		OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
		Mode::empty(),
	)
	.and_then(|_| access(cwd, Access::EXEC_OK))
	.map_err(io::Error::from)
}
