use ui::Stream;

use super::quiet_stream::QuietStream;
use super::run_hook::RunHook;

pub(super) struct QuietCapture {
	limit: usize,
	stderr: QuietStream,
	stdout: QuietStream,
}

impl QuietCapture {
	pub(super) fn end(&mut self, hook: &RunHook<'_>) {
		self.stdout.end(hook.line);
		self.stderr.end(hook.stderr_line);
	}

	pub(super) fn into_stdout_and_stderr(self) -> (Vec<u8>, Vec<u8>) {
		(self.stdout.into_byte_list(), self.stderr.into_byte_list())
	}

	pub(super) fn keep(&mut self, stream: Stream, read: &[u8], hook: &RunHook<'_>) -> bool {
		let line_read = hook.line_read(stream);
		let kept = match stream {
			Stream::Stderr => &mut self.stderr,
			Stream::Stdout => &mut self.stdout,
		};
		if read.is_empty() {
			kept.end(line_read);
		}
		kept.keep(read, self.limit, line_read)
	}

	pub(super) fn new(limit: u64) -> Self {
		Self {
			limit: usize::try_from(limit).unwrap_or(usize::MAX),
			stderr: QuietStream::new(),
			stdout: QuietStream::new(),
		}
	}
}
