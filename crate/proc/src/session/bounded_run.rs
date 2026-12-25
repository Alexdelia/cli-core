use super::finished::Finished;
use super::run_stop::RunStop;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundedRun {
	pub finished: Finished,
	pub stop: Option<RunStop>,
}
