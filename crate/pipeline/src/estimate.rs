use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estimate {
	Remaining(Duration),
	Short,
	Unknown,
}
