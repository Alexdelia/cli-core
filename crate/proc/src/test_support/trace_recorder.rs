use tracing::subscriber::{DefaultGuard, set_default};
use tracing_subscriber::filter::Targets;

use crate::diagnostic::PreSessionBuffer;

pub(crate) struct TraceRecorder {
	_guard: DefaultGuard,
	buffer: PreSessionBuffer,
}

impl TraceRecorder {
	pub(crate) fn hold() -> Self {
		let buffer = PreSessionBuffer::default();
		let filter: Targets = "trace".parse().unwrap();
		Self {
			_guard: set_default(buffer.subscriber(filter)),
			buffer,
		}
	}

	pub(crate) fn message_list(&self) -> Vec<String> {
		self.buffer.drain().message_list()
	}
}

pub(crate) fn recorded_under_trace(body: impl FnOnce()) -> Vec<String> {
	let recorder = TraceRecorder::hold();
	body();
	recorder.message_list()
}
