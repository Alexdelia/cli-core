use std::fs::File;
use std::io;
use std::os::unix::fs::FileExt as _;
use std::process::Stdio;

use rustix::fs::{MemfdFlags, memfd_create};

use crate::program::Program;
use crate::runner::SpawnError;

const NAME: &str = "stdin";

pub(crate) fn child_stdin(program: &Program, otherwise: Stdio) -> Result<Stdio, SpawnError> {
	program
		.stdin_byte_list()
		.map_or(Ok(otherwise), |byte_list| {
			memory_file(byte_list)
				.map(Stdio::from)
				.map_err(SpawnError::other)
		})
}

fn memory_file(byte_list: &[u8]) -> io::Result<File> {
	memfd_create(NAME, MemfdFlags::CLOEXEC)
		.map_err(io::Error::from)
		.map(File::from)
		.map_or_else(Err, |file| file.write_all_at(byte_list, 0).map(|()| file))
}
