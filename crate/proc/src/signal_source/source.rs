use std::io;

use clock::Clock;

use super::{Interrupt, WindowChangeStream};
use crate::runner::LocalFuture;

pub trait SignalSource {
	fn listen<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>>;

	fn window_change<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn WindowChangeStream + 'clock>>;
}

pub trait InterruptStream {
	fn next(&mut self) -> LocalFuture<'_, Option<Interrupt>>;
}
