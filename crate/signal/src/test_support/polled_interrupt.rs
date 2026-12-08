use std::collections::VecDeque;
use std::future;
use std::io;
use std::task::Poll;

use clock::Clock;
use proc::test_support::interrupt_only_source::InterruptOnlySource;
use proc::{Interrupt, InterruptStream, LocalFuture};

#[derive(Debug)]
pub struct PolledInterrupt(Vec<Poll<Option<Interrupt>>>);

impl PolledInterrupt {
	#[must_use]
	pub const fn new(poll_list: Vec<Poll<Option<Interrupt>>>) -> Self {
		Self(poll_list)
	}
}

struct PolledStream(VecDeque<Poll<Option<Interrupt>>>);

impl InterruptOnlySource for PolledInterrupt {
	fn listen_interrupt<'clock>(
		&self,
		_clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		Ok(Box::new(PolledStream(self.0.iter().copied().collect())))
	}
}

impl InterruptStream for PolledStream {
	fn next(&mut self) -> LocalFuture<'_, Option<Interrupt>> {
		Box::pin(future::poll_fn(|_| {
			self.0.pop_front().unwrap_or(Poll::Pending)
		}))
	}
}
