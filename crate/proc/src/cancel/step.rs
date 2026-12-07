use super::LeaderSide;
use crate::runner::Signal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
	LeaderSignal(Signal, LeaderSide),
	Signal(Signal),
	StopReading,
}
