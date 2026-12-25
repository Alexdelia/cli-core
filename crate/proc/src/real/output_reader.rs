use std::os::fd::BorrowedFd;

use ui::Stream;

use super::hang_up::hung_up;
use super::output_decoder::{OutputDecoder, OutputRead};
use super::output_source::OutputSource;

pub(super) struct OutputReader<R> {
	decoder: OutputDecoder,
	source: R,
}

impl<R> OutputReader<R>
where
	R: OutputSource,
{
	pub(super) fn hung_up(&self) -> bool {
		hung_up(self.source.as_fd())
	}

	pub(super) fn new(source: R, stream: Stream) -> Self {
		Self {
			decoder: OutputDecoder::new(stream),
			source,
		}
	}

	pub(super) fn passing_through(source: R, stream: Stream) -> Self {
		Self {
			decoder: OutputDecoder::new(stream).passing_through(),
			source,
		}
	}

	pub(super) fn quiet(source: R, stream: Stream) -> Self {
		Self {
			decoder: OutputDecoder::new(stream).quiet(),
			source,
		}
	}

	pub(super) async fn read(&mut self) -> OutputRead {
		let read = self.source.read_into(self.decoder.buffer()).await;
		self.decoder.decode(read)
	}

	pub(super) fn terminal(&self) -> Option<BorrowedFd<'_>> {
		R::TERMINAL.then(|| self.source.as_fd())
	}
}
