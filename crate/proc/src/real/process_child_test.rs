use std::collections::VecDeque;
use std::io;

use rustix::io::{Errno, write};
use ui::Stream;

use super::process_child::absorb;
use crate::real::output_decoder::OutputDecoder;
use crate::real::output_reader::OutputReader;
use crate::real::pty_pair::{OutputProcessing, PtyPair};
use crate::runner::ChildEvent;

#[tokio::test]
async fn read_error_releases_the_terminal() {
	let (master, slave) = PtyPair::open(None, OutputProcessing::Off)
		.unwrap()
		.into_parts();
	let mut reader = Some(OutputReader::new(master, Stream::Stdout));
	assert!(reader.as_ref().and_then(OutputReader::terminal).is_some());
	let failed = OutputDecoder::new(Stream::Stdout).decode(Err(io::Error::from(Errno::BADF)));
	let mut pending = VecDeque::new();
	absorb(&mut pending, &mut reader, failed);
	assert!(reader.is_none());
	assert_eq!(
		Vec::from(pending),
		[ChildEvent::ReadFailed {
			stream: Stream::Stdout,
			message: io::Error::from(Errno::BADF).to_string(),
		}]
	);
	assert_eq!(write(&slave, b"after\n"), Err(Errno::IO));
}
