use std::io;

use clock::Clock;

use super::interrupt_only_source::InterruptOnlySource;
use crate::signal_source::InterruptStream;

#[derive(Clone, Copy, Debug)]
pub struct RefusedInterrupt;

impl InterruptOnlySource for RefusedInterrupt {
	fn listen_interrupt<'clock>(
		&self,
		_clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		Err(io::Error::from(io::ErrorKind::PermissionDenied))
	}
}
