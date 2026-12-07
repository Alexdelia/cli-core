use ui::Level;

use super::pre_session_buffer::PreSessionBuffer;
use crate::diagnostic::debug_entry::DebugEntry;

fn entry(index: usize) -> DebugEntry {
	DebugEntry::new(Level::Debug, "cli".to_owned(), index.to_string())
}

#[test]
fn full_buffer_drops_the_oldest_and_counts_it() {
	let buffer = PreSessionBuffer::default();
	for index in 0..=1000 {
		buffer.push(entry(index));
	}
	let buffered = buffer.drain();
	assert_eq!(buffered.entry_list().len(), 1000);
	assert_eq!(
		buffered.entry_list().front().map(DebugEntry::message),
		Some("1")
	);
	assert_eq!(
		buffered.entry_list().back().map(DebugEntry::message),
		Some("1000")
	);
	assert_eq!(buffered.dropped(), 1);
}

#[test]
fn drain_empties_the_buffer() {
	let buffer = PreSessionBuffer::bounded(2);
	buffer.push(entry(0));
	assert_eq!(buffer.drain().entry_list().len(), 1);
	let empty = buffer.drain();
	assert!(empty.entry_list().is_empty());
	assert_eq!(empty.dropped(), 0);
}
