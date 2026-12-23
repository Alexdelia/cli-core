use std::fs::{self, File};
use std::os::unix::fs::FileExt as _;

use super::extent::Extent;
use super::ledger_file::read;
use crate::test_support::sample_key;

#[test]
fn key_appended_over_a_partial_tail_after_the_measure_is_not_read() {
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("ledger");
	let [first, second, late] = ["first", "second", "late"].map(sample_key);
	let content = [
		&first.to_byte_array(),
		&second.to_byte_array(),
		b"partial".as_slice(),
	];
	fs::write(&path, content.concat()).unwrap();
	let file = File::options().read(true).write(true).open(&path).unwrap();
	let extent = Extent::of(&file).unwrap();
	file.write_all_at(&late.to_byte_array(), extent.byte_count())
		.unwrap();
	assert_eq!(read(&file, extent).unwrap(), [first, second]);
}
