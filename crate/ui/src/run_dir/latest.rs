use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process;

pub const LATEST: &str = "latest";

pub fn point_latest(root: &Path, run: &Path) -> io::Result<()> {
	let staging = root.join(format!(".{LATEST}.{}", process::id()));
	if let Err(error) = fs::remove_file(&staging)
		&& error.kind() != io::ErrorKind::NotFound
	{
		return Err(error);
	}
	symlink(run, &staging)?;
	fs::rename(&staging, root.join(LATEST))
}
