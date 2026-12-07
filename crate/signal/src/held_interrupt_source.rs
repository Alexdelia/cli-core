use std::fmt::{self, Debug, Formatter};
use std::io;

use clock::Clock;
use proc::{Interrupt, InterruptStream, LocalFuture, SignalSource, WindowChangeStream};

use crate::SignalWatch;

pub struct HeldInterruptSource<'held, 'watch> {
	pub source: &'held dyn SignalSource,
	pub watch: &'held SignalWatch<'watch>,
}

struct HeldStream<'clock> {
	held: Option<Interrupt>,
	stream: Box<dyn InterruptStream + 'clock>,
}

impl Debug for HeldInterruptSource<'_, '_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("HeldInterruptSource")
			.field("watch", self.watch)
			.finish_non_exhaustive()
	}
}

impl SignalSource for HeldInterruptSource<'_, '_> {
	fn listen<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		let held = self.watch.held();
		let stream = self.source.listen(clock)?;
		Ok(Box::new(HeldStream { held, stream }))
	}

	fn window_change<'clock>(
		&self,
		clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn WindowChangeStream + 'clock>> {
		self.source.window_change(clock)
	}
}

impl InterruptStream for HeldStream<'_> {
	fn next(&mut self) -> LocalFuture<'_, Option<Interrupt>> {
		match self.held.take() {
			Some(interrupt) => Box::pin(async move { Some(interrupt) }),
			None => self.stream.next(),
		}
	}
}
