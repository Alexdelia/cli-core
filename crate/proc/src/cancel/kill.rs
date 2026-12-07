use super::Step;
use crate::runner::Signal;

pub(super) fn kill(cause: &'static str) -> Step {
	tracing::debug!(cause, "killing the process group");
	Step::Signal(Signal::Kill)
}
