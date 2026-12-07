use std::io;

use clock::Clock;
use tokio::signal::unix::{SignalKind, signal};

use super::signal_stream::SignalStream;
use super::{Interrupt, InterruptStream, SignalSource, WindowChangeStream};

const LISTENED: [(SignalKind, Interrupt); 3] = [
	(SignalKind::interrupt(), Interrupt::Interrupt),
	(SignalKind::terminate(), Interrupt::Terminate),
	(SignalKind::hangup(), Interrupt::Hangup),
];

#[derive(Clone, Copy, Debug)]
pub struct ProcessSignal;

impl ProcessSignal {
	pub(crate) fn listen_list(
		signal_list: &[(SignalKind, Interrupt)],
	) -> io::Result<Box<dyn InterruptStream>> {
		signal_list
			.iter()
			.map(|&(kind, interrupt)| signal(kind).map(|listener| (listener, interrupt)))
			.collect::<io::Result<Vec<_>>>()
			.map(|listener_list| -> Box<dyn InterruptStream> {
				Box::new(SignalStream::new(listener_list))
			})
	}
}

impl SignalSource for ProcessSignal {
	fn listen<'clock>(
		&self,
		_clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn InterruptStream + 'clock>> {
		Self::listen_list(&LISTENED)
	}

	fn window_change<'clock>(
		&self,
		_clock: &'clock dyn Clock,
	) -> io::Result<Box<dyn WindowChangeStream + 'clock>> {
		signal(SignalKind::window_change())
			.map(|listener| -> Box<dyn WindowChangeStream> { Box::new(listener) })
	}
}
