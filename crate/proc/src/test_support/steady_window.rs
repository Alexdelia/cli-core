use std::future;

use crate::runner::LocalFuture;
use crate::signal_source::WindowChangeStream;

pub(crate) struct SteadyWindow;

impl WindowChangeStream for SteadyWindow {
	fn next(&mut self) -> LocalFuture<'_, Option<()>> {
		Box::pin(future::pending())
	}
}
