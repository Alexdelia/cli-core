use std::cell::{Cell, RefCell};
use std::fmt::{self, Debug, Formatter};
use std::time::Duration;

use app::Exit;
use clock::Clock;
use proc::{Interrupt, InterruptStream};
use tokio::runtime::Runtime;
use ui::Stdio;

const POLL_SLICE: Duration = Duration::from_millis(1);

pub struct SignalWatch<'watch> {
	clock: &'watch dyn Clock,
	received: Cell<Option<Interrupt>>,
	runtime: &'watch Runtime,
	stream: RefCell<Box<dyn InterruptStream + 'watch>>,
}

impl<'watch> SignalWatch<'watch> {
	pub fn checked(&self) -> Result<(), Exit> {
		self.polled()
			.map_or(Ok(()), |interrupt| Err(signaled(interrupt)))
	}

	pub fn completed<T, Work>(&self, work: Work) -> T
	where
		Work: AsyncFnOnce(&dyn Clock) -> T,
	{
		self.runtime.block_on(work(self.clock))
	}

	pub fn held(&self) -> Option<Interrupt> {
		self.polled()
	}

	pub fn interruptible<T, Work>(&self, stdio: &mut Stdio, work: Work) -> Result<T, Exit>
	where
		Work: AsyncFnOnce(&mut Stdio, &dyn Clock) -> T,
	{
		if let Some(interrupt) = self.received.get() {
			return Err(signaled(interrupt));
		}
		let mut stream = self.stream.borrow_mut();
		self.runtime.block_on(async {
			tokio::select! {
				biased;
				Some(interrupt) = stream.next() => Err(signaled(interrupt)),
				done = work(stdio, self.clock) => Ok(done),
			}
		})
	}

	pub(crate) fn new(
		runtime: &'watch Runtime,
		clock: &'watch dyn Clock,
		stream: Box<dyn InterruptStream + 'watch>,
	) -> Self {
		Self {
			clock,
			received: Cell::new(None),
			runtime,
			stream: RefCell::new(stream),
		}
	}

	fn polled(&self) -> Option<Interrupt> {
		let polled = self.received.get().or_else(|| {
			let mut stream = self.stream.borrow_mut();
			self.runtime.block_on(async {
				tokio::select! {
					biased;
					Some(interrupt) = stream.next() => Some(interrupt),
					() = self.clock.sleep(POLL_SLICE) => None,
				}
			})
		});
		self.received.set(polled);
		polled
	}

	pub fn watched(
		&self,
		stdio: &mut Stdio,
		work: &mut dyn FnMut(&mut Stdio, &dyn Fn() -> bool),
	) -> Option<Interrupt> {
		work(stdio, &|| self.polled().is_some());
		self.received.get()
	}
}

impl Debug for SignalWatch<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("SignalWatch")
			.field("received", &self.received.get())
			.finish_non_exhaustive()
	}
}

fn signaled(interrupt: Interrupt) -> Exit {
	Exit::signaled(interrupt.number())
}
