use std::io;

use clock::Clock;
use ui::EventLog;

use crate::journal::Journal;
use crate::runner::LocalFuture;
use crate::signal_source::{SignalSource, WindowChangeStream};

pub(super) fn window_change<'clock>(
	log: &EventLog<'_>,
	signal_source: &dyn SignalSource,
	clock: &'clock dyn Clock,
) -> Option<io::Result<Box<dyn WindowChangeStream + 'clock>>> {
	log.size()
		.is_some()
		.then(|| signal_source.window_change(clock))
}

pub(super) fn redraw_on_window_change<'window>(
	window_change: Option<io::Result<Box<dyn WindowChangeStream + 'window>>>,
	journal: &'window Journal,
	clock: &'window dyn Clock,
) -> LocalFuture<'window, ()> {
	Box::pin(async move {
		let Some(mut stream) = window_change.and_then(listening) else {
			return;
		};
		while stream.next().await.is_some() {
			journal.check_size(clock.now());
		}
	})
}

fn listening<S>(listened: io::Result<S>) -> Option<S> {
	listened
		.inspect_err(|error| tracing::debug!("cannot listen for window changes: {error}"))
		.ok()
}
