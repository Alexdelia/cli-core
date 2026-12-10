use std::future;
use std::io;
use std::task::Poll;

use clock::Clock;
use proc::test_support::interrupt_only_source::InterruptOnlySource;
use proc::{Interrupt, InterruptStream, LocalFuture};
use ui::test_support::shared_buffer::SharedBuffer;

#[derive(Debug)]
pub(crate) struct OutputInterrupt(SharedBuffer);

impl OutputInterrupt {
	pub(crate) const fn new(watched: SharedBuffer) -> Self {
		Self(watched)
	}
}

struct OutputStream(SharedBuffer);

impl InterruptOnlySource for OutputInterrupt {
	fn listen_interrupt<'clock>(
		&self,
		_clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		Ok(Box::new(OutputStream(self.0.clone())))
	}
}

impl InterruptStream for OutputStream {
	fn next(&mut self) -> LocalFuture<'_, Option<Interrupt>> {
		Box::pin(future::poll_fn(|context| {
			if self.0.text().is_some_and(|text| !text.is_empty()) {
				Poll::Ready(Some(Interrupt::Interrupt))
			} else {
				context.waker().wake_by_ref();
				Poll::Pending
			}
		}))
	}
}
