use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FlightRun {
	pub label: String,
	pub pid: u32,
	pub run_dir: PathBuf,
	pub started: Timestamp,
}
