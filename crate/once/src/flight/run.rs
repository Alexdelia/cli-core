use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::stored_path;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FlightRun {
	pub label: String,
	pub pid: u32,
	#[serde(with = "stored_path")]
	pub run_dir: PathBuf,
	pub started: Timestamp,
}
