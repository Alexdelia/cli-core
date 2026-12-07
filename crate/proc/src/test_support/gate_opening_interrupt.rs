use std::io;
use std::time::Duration;

use clock::Clock;

use super::gate::Gate;
use super::gate_opening_stream::GateOpeningStream;
use super::interrupt_only_source::InterruptOnlySource;
use super::scripted_stream::ScriptedStream;
use crate::signal_source::{Interrupt, InterruptStream};

pub(crate) struct GateOpeningInterrupt {
	gate: Gate,
	interrupt_list: Vec<(Duration, Interrupt)>,
	open_at: Duration,
}

impl GateOpeningInterrupt {
	pub(crate) const fn new(
		interrupt_list: Vec<(Duration, Interrupt)>,
		open_at: Duration,
		gate: Gate,
	) -> Self {
		Self {
			gate,
			interrupt_list,
			open_at,
		}
	}
}

impl InterruptOnlySource for GateOpeningInterrupt {
	fn listen_interrupt<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		Ok(Box::new(GateOpeningStream::new(
			ScriptedStream::new(clock, &self.interrupt_list),
			clock,
			clock.elapsed().saturating_add(self.open_at),
			self.gate.clone(),
		)))
	}
}
