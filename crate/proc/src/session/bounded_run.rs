use super::finished::Finished;
use super::run_stop::RunStop;
use crate::runner::Leftover;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundedRun {
	pub finished: Finished,
	pub leftover_list: Vec<Leftover>,
	pub stop: Option<RunStop>,
}
