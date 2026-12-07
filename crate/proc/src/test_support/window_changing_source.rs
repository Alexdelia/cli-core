use std::io;
use std::time::Duration;

use clock::Clock;

use super::scripted_stream::ScriptedStream;
use super::scripted_window_stream::ScriptedWindowStream;
use crate::signal_source::{InterruptStream, SignalSource, WindowChangeStream};

pub(crate) struct WindowChangingSource(Vec<Duration>);

impl WindowChangingSource {
	pub(crate) const fn new(change_list: Vec<Duration>) -> Self {
		Self(change_list)
	}
}

impl SignalSource for WindowChangingSource {
	fn listen<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		Ok(Box::new(ScriptedStream::new(clock, &[])))
	}

	fn window_change<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn WindowChangeStream + 'clock>> {
		Ok(Box::new(ScriptedWindowStream::new(clock, &self.0)))
	}
}
