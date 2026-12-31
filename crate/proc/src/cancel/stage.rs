use std::future;

use clock::Sleep;
use tokio::task::yield_now;

use super::Step;
use super::kill::kill;
use crate::runner::Signal;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Phase {
	Draining,
	Exited,
	Graced,
	GroupGone,
	#[default]
	Running,
	Terminating,
}

pub(super) struct Stage {
	phase: Phase,
	sleep: Sleep,
}

impl Default for Stage {
	fn default() -> Self {
		Self::at(Phase::Running)
	}
}

impl Stage {
	pub(super) fn at(phase: Phase) -> Self {
		Self::sleeping(phase, Box::pin(future::pending()))
	}

	pub(super) async fn due(&mut self) -> Step {
		match self.phase {
			Phase::Exited => {
				self.phase = Phase::Terminating;
				yield_now().await;
				Step::Signal(Signal::Terminate)
			}
			Phase::Terminating => Step::Signal(Signal::Terminate),
			Phase::Graced => {
				(&mut self.sleep).await;
				kill("grace expired")
			}
			Phase::GroupGone | Phase::Draining => {
				(&mut self.sleep).await;
				Step::StopReading
			}
			Phase::Running => future::pending().await,
		}
	}

	pub(super) const fn enter(&mut self, phase: Phase) {
		self.phase = phase;
	}

	pub(super) const fn phase(&self) -> Phase {
		self.phase
	}

	pub(super) const fn sleeping(phase: Phase, sleep: Sleep) -> Self {
		Self { phase, sleep }
	}
}
