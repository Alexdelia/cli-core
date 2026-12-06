use std::fs::DirBuilder;
use std::io;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::PathBuf;

use tempfile::TempDir;

pub(crate) fn private_root(tmp: &TempDir) -> io::Result<PathBuf> {
	let root = tmp.path().join("demo-1").join("log");
	DirBuilder::new()
		.recursive(true)
		.mode(0o700)
		.create(&root)
		.map(|()| root)
}
