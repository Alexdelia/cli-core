use std::io;
use std::time::Duration;

use clock::Clock;

use super::gate::Gate;
use super::gate_waiting_stream::GateWaitingStream;
use super::interrupt_only_source::InterruptOnlySource;
use crate::signal_source::{Interrupt, InterruptStream};

pub(crate) struct GateWaitingInterrupt {
	after: Duration,
	gate: Gate,
	interrupt: Interrupt,
}

impl GateWaitingInterrupt {
	pub(crate) const fn new(interrupt: Interrupt, after: Duration, gate: Gate) -> Self {
		Self {
			after,
			gate,
			interrupt,
		}
	}
}

impl InterruptOnlySource for GateWaitingInterrupt {
	fn listen_interrupt<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		Ok(Box::new(GateWaitingStream::new(
			self.interrupt,
			clock,
			clock.elapsed().saturating_add(self.after),
			self.gate.clone(),
		)))
	}
}
