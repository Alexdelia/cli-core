use std::path::{Path, PathBuf};

const FALLBACK_TMPDIR: &str = "/tmp";
const LOG_DIR: &str = "log";

#[must_use]
pub fn log_root(app_name: &'static str, tmpdir: Option<&Path>, uid: u32) -> PathBuf {
	tmpdir
		.filter(|dir| !dir.as_os_str().is_empty())
		.unwrap_or_else(|| Path::new(FALLBACK_TMPDIR))
		.join(format!("{app_name}-{uid}"))
		.join(LOG_DIR)
}
