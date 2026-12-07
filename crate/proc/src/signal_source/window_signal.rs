use tokio::signal::unix::Signal as UnixSignal;

use super::WindowChangeStream;
use crate::runner::LocalFuture;

impl WindowChangeStream for UnixSignal {
	fn next(&mut self) -> LocalFuture<'_, Option<()>> {
		Box::pin(self.recv())
	}
}
