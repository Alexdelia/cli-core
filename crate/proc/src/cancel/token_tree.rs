use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio_util::sync::CancellationToken;

use crate::error::ProcError;
use crate::runner::Signal;
use crate::signal_source::Interrupt;

pub(crate) struct TokenTree {
	first: OnceLock<Interrupt>,
	kill: CancellationToken,
	release: CancellationToken,
	releasing: AtomicBool,
	run: CancellationToken,
}

impl TokenTree {
	pub(crate) fn active(&self) -> &CancellationToken {
		if self.releasing.load(Ordering::Relaxed) {
			&self.release
		} else {
			&self.run
		}
	}

	pub(crate) fn enter_release_phase(&self) {
		self.releasing.store(true, Ordering::Relaxed);
	}

	pub(crate) fn first(&self) -> Option<Interrupt> {
		self.first.get().copied()
	}

	pub(crate) fn forwarded(&self) -> Signal {
		self.first().map_or(Signal::Terminate, Interrupt::forwarded)
	}

	pub(crate) fn interrupt(&self, interrupt: Interrupt) {
		if self.first.set(interrupt).is_ok() {
			self.run.cancel();
		} else {
			self.kill.cancel();
		}
	}

	pub(crate) const fn kill(&self) -> &CancellationToken {
		&self.kill
	}

	pub(crate) fn new() -> Self {
		let kill = CancellationToken::new();
		let run = kill.child_token();
		let release = kill.child_token();
		Self {
			kill,
			run,
			release,
			releasing: AtomicBool::new(false),
			first: OnceLock::new(),
		}
	}

	pub(crate) fn proceed(&self) -> Result<(), ProcError> {
		if self.active().is_cancelled() {
			Err(ProcError::Cancelled)
		} else {
			Ok(())
		}
	}

	pub(crate) const fn run(&self) -> &CancellationToken {
		&self.run
	}
}
