use std::fs;
use std::io;
use std::path::PathBuf;

use app::test_support::sandbox::Sandbox;

use crate::{ConfigEnv, file_path};

const CONFIG_HOME_DIR: &str = "xdg";

pub fn located_sandbox() -> io::Result<Sandbox> {
	Sandbox::new().and_then(located)
}

#[must_use]
pub fn config_file(sandbox: &Sandbox) -> PathBuf {
	file_path(sandbox.env.app, &ConfigEnv::from(&sandbox.env)).unwrap_or_default()
}

pub fn write_config(sandbox: &Sandbox, text: &str) -> io::Result<()> {
	fs::write(config_file(sandbox), text)
}

fn located(mut sandbox: Sandbox) -> io::Result<Sandbox> {
	sandbox.env.config_home = Some(sandbox.dir.path().join(CONFIG_HOME_DIR));
	config_file(&sandbox)
		.parent()
		.map_or(Ok(()), fs::create_dir_all)
		.map(|()| sandbox)
}
