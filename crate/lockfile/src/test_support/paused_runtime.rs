use std::io;

use tokio::runtime::{Builder, Runtime};

pub(crate) fn paused_runtime() -> io::Result<Runtime> {
	Builder::new_current_thread()
		.enable_all()
		.start_paused(true)
		.build()
}
