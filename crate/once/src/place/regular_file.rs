use std::fs::File;
use std::io;
use std::path::Path;

use rustix::fs::{Mode, OFlags, open};
use rustix::io::Errno;

pub(crate) fn open_regular(path: &Path) -> io::Result<Option<File>> {
	let flag_list = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
	match open(path, flag_list, Mode::empty()) {
		Ok(descriptor) => regular(File::from(descriptor)),
		Err(Errno::NOENT | Errno::NOTDIR | Errno::LOOP | Errno::NXIO) => Ok(None),
		Err(errno) => Err(errno.into()),
	}
}

fn regular(file: File) -> io::Result<Option<File>> {
	file.metadata()
		.map(|metadata| metadata.is_file().then_some(file))
}
