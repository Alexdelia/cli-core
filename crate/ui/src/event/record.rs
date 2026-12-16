use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::kind::Event;
use super::task_id::TaskId;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "report"), derive(Eq))]
pub struct Record {
	pub at: Timestamp,
	pub event: Event,
	pub seq: u64,
	pub task: Option<TaskId>,
}
