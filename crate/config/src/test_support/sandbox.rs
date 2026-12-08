use std::fs;
use std::io;
use std::path::PathBuf;

use app::test_support::demo_app::DEMO;
use tempfile::TempDir;

use crate::{ConfigEnv, file_path};

#[derive(Debug)]
pub struct Sandbox {
	pub dir: TempDir,
	pub env: ConfigEnv,
	pub file: PathBuf,
}

impl Sandbox {
	fn in_dir(dir: TempDir) -> io::Result<Self> {
		let env = ConfigEnv {
			config_home: Some(dir.path().join("xdg")),
			home: Some(dir.path().join("home")),
		};
		let file = file_path(DEMO, &env).unwrap_or_default();
		file.parent()
			.map_or(Ok(()), fs::create_dir_all)
			.map(|()| Self { dir, env, file })
	}

	pub fn new() -> io::Result<Self> {
		TempDir::new().and_then(Self::in_dir)
	}

	pub fn write(&self, text: &str) -> io::Result<()> {
		fs::write(&self.file, text)
	}
}
