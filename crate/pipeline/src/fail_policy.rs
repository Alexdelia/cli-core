use std::time::Duration;

pub const FINISH_WITHIN: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailPolicy {
	Fast { finish_within: Duration },
	KeepGoing,
}
