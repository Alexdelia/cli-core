use std::io;

use clock::Clock;

use super::scripted_stream::ScriptedStream;
use crate::signal_source::{InterruptStream, SignalSource, WindowChangeStream};

pub(crate) struct RefusedWindowChange;

impl SignalSource for RefusedWindowChange {
	fn listen<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		Ok(Box::new(ScriptedStream::new(clock, &[])))
	}

	fn window_change<'clock>(
		&self,
		_clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn WindowChangeStream + 'clock>> {
		Err(io::Error::from(io::ErrorKind::PermissionDenied))
	}
}
