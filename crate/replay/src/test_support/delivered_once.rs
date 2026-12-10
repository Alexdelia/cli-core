use std::cell::Cell;
use std::io;
use std::time::Duration;

use clock::Clock;
use proc::test_support::interrupt_only_source::InterruptOnlySource;
use proc::test_support::scripted_interrupt::ScriptedInterrupt;
use proc::{Interrupt, InterruptStream};

#[derive(Debug)]
pub(crate) struct DeliveredOnce {
	first: ScriptedInterrupt,
	later: ScriptedInterrupt,
	listened: Cell<bool>,
}

impl DeliveredOnce {
	pub(crate) fn new(interrupt: Interrupt) -> Self {
		Self {
			first: ScriptedInterrupt::new(vec![(Duration::ZERO, interrupt)]),
			later: ScriptedInterrupt::new(Vec::new()),
			listened: Cell::new(false),
		}
	}
}

impl InterruptOnlySource for DeliveredOnce {
	fn listen_interrupt<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		if self.listened.replace(true) {
			self.later.listen_interrupt(clock)
		} else {
			self.first.listen_interrupt(clock)
		}
	}
}
