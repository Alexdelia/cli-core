use std::path::PathBuf;

use jiff::Timestamp;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedRun {
	pub run_dir: PathBuf,
	pub started: Timestamp,
}
