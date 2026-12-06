use std::fs::{self, DirBuilder, Metadata};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};

use rustix::process::getuid;

use super::create_error::CreateError;
use super::run_id::RunId;

const PRIVATE_ANCESTOR_COUNT: usize = 2;
const PRIVATE_MODE: u32 = 0o700;
const SHARED_MODE_BIT: u32 = 0o077;

pub fn create(root: &Path, id: RunId) -> Result<(RunId, PathBuf), CreateError> {
	create_owned_by(root, id, getuid().as_raw())
}

pub(super) fn create_owned_by(
	root: &Path,
	mut id: RunId,
	uid: u32,
) -> Result<(RunId, PathBuf), CreateError> {
	let mut level_list: Vec<&Path> = root.ancestors().take(PRIVATE_ANCESTOR_COUNT).collect();
	level_list.reverse();
	for dir in level_list {
		make_private(dir, uid).map_err(creating(dir))?;
	}
	loop {
		let run = root.join(id.to_string());
		match private_builder().create(&run) {
			Ok(()) => return Ok((id, run)),
			Err(error) if error.kind() == io::ErrorKind::AlreadyExists => id.bump(),
			Err(error) => return Err(creating(root)(error)),
		}
	}
}

fn creating(dir: &Path) -> impl FnOnce(io::Error) -> CreateError {
	let failed_dir = dir.to_path_buf();
	move |source| CreateError {
		dir: failed_dir,
		source,
	}
}

fn ensure_private(dir: &Path, uid: u32) -> io::Result<()> {
	if fs::symlink_metadata(dir).is_ok_and(|metadata| is_private(&metadata, uid)) {
		Ok(())
	} else {
		Err(io::ErrorKind::PermissionDenied.into())
	}
}

fn is_private(metadata: &Metadata, uid: u32) -> bool {
	metadata.is_dir() && metadata.uid() == uid && metadata.mode() & SHARED_MODE_BIT == 0
}

fn make_private(dir: &Path, uid: u32) -> io::Result<()> {
	match private_builder().create(dir) {
		Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
		Ok(()) | Err(_) => ensure_private(dir, uid),
	}
}

fn private_builder() -> DirBuilder {
	let mut builder = DirBuilder::new();
	let _private = builder.mode(PRIVATE_MODE);
	builder
}
