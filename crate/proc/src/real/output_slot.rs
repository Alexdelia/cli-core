use std::collections::VecDeque;
use std::future;

use ui::Stream;

use super::output_decoder::OutputRead;
use super::output_reader::OutputReader;
use super::output_source::OutputSource;
use crate::runner::ChildEvent;

pub(super) fn absorb<R>(
	pending: &mut VecDeque<ChildEvent>,
	slot: &mut Option<OutputReader<R>>,
	read: OutputRead,
) {
	let (event_list, closed) = read.into_parts();
	pending.extend(event_list);
	if closed {
		*slot = None;
	}
}

pub(super) fn pipe_reader<R>(pipe: R, stream: Stream, quiet: bool) -> OutputReader<R>
where
	R: OutputSource,
{
	if quiet {
		OutputReader::quiet(pipe, stream)
	} else {
		OutputReader::new(pipe, stream)
	}
}

pub(super) async fn read_open<R>(slot: &mut Option<OutputReader<R>>) -> OutputRead
where
	R: OutputSource,
{
	match slot.as_mut() {
		Some(reader) => reader.read().await,
		None => future::pending().await,
	}
}
