use ui::{ChildLine, Stream};

use crate::test_support::child_chunk::{child_chunk, partial_chunk};

#[test]
fn byte_len_counts_line_byte_and_line_overhead() {
	assert_eq!(
		child_chunk(Stream::Stdout, &["abc", "de"]).byte_len(),
		5 + 2 * size_of::<ChildLine>()
	);
}

#[test]
fn empty_line_costs_its_overhead() {
	assert_eq!(
		child_chunk(Stream::Stdout, &[""]).byte_len(),
		size_of::<ChildLine>()
	);
}

#[test]
fn byte_len_counts_partial_byte() {
	assert_eq!(
		partial_chunk(Stream::Stdout, "1/8").byte_len(),
		3 + size_of::<ChildLine>()
	);
}

#[test]
fn chunk_without_line_reserves_one_byte() {
	assert_eq!(child_chunk(Stream::Stdout, &[]).byte_len(), 1);
}
