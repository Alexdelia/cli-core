use std::io;

use clock::Clock;

use super::steady_window::SteadyWindow;
use crate::signal_source::{InterruptStream, SignalSource, WindowChangeStream};

pub trait InterruptOnlySource {
	fn listen_interrupt<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>>;
}

impl<S: InterruptOnlySource> SignalSource for S {
	fn listen<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		self.listen_interrupt(clock)
	}

	fn window_change<'clock>(
		&self,
		_clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn WindowChangeStream + 'clock>> {
		Ok(Box::new(SteadyWindow))
	}
}
