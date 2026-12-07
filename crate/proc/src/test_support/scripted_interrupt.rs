use std::io;
use std::time::Duration;

use clock::Clock;

use super::interrupt_only_source::InterruptOnlySource;
use super::scripted_stream::ScriptedStream;
use crate::signal_source::{Interrupt, InterruptStream};

#[derive(Debug)]
pub struct ScriptedInterrupt(Vec<(Duration, Interrupt)>);

impl ScriptedInterrupt {
	#[must_use]
	pub const fn new(interrupt_list: Vec<(Duration, Interrupt)>) -> Self {
		Self(interrupt_list)
	}
}

impl InterruptOnlySource for ScriptedInterrupt {
	fn listen_interrupt<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		Ok(Box::new(ScriptedStream::new(clock, &self.0)))
	}
}
