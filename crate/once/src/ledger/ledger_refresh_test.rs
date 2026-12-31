use std::fs::{self, File};
use std::io::{ErrorKind, Write as _};
use std::path::PathBuf;

use proptest::prelude::*;

use super::{LEDGER_LIMIT, Ledger};
use crate::Key;
use crate::test_support::{ScratchStore, fixed_seed, sample_key, set_mode};

#[derive(Clone, Debug)]
enum Step {
	Refresh,
	Tear(usize),
	Write(usize, Vec<u8>),
}

fn ledger(scratch: &ScratchStore) -> Ledger {
	scratch.store.ledger(&sample_key("lint")).unwrap()
}

fn path(scratch: &ScratchStore) -> PathBuf {
	scratch.entry("ledger", &sample_key("lint"))
}

fn read_byte_count() -> u64 {
	fs::read_to_string("/proc/thread-self/io")
		.unwrap()
		.lines()
		.find_map(|line| line.strip_prefix("rchar: "))
		.unwrap()
		.parse()
		.unwrap()
}

#[test]
fn key_of_another_run_is_known_after_a_refresh() {
	let scratch = ScratchStore::new().unwrap();
	let (mut own, mut other) = (ledger(&scratch), ledger(&scratch));
	assert!(!own.refresh().unwrap());
	other.add(&[sample_key("first")]).unwrap();
	assert!(!own.contains(&sample_key("first")));
	assert!(own.refresh().unwrap());
	assert!(own.contains(&sample_key("first")));
	own.add(&[sample_key("own")]).unwrap();
	assert!(!own.refresh().unwrap());
	other.add(&[sample_key("second")]).unwrap();
	assert!(own.refresh().unwrap());
	assert!(own.contains(&sample_key("second")));
	assert!(!own.refresh().unwrap());
	assert_eq!(own.len(), 3);
}

#[test]
fn refresh_reads_only_the_tail() {
	const KEY_COUNT: usize = 50_000;
	let scratch = ScratchStore::new().unwrap();
	let key_list: Vec<Key> = (0..KEY_COUNT)
		.map(|index| sample_key(&format!("key-{index}")))
		.collect();
	ledger(&scratch).add(&key_list).unwrap();
	let (mut own, mut other) = (ledger(&scratch), ledger(&scratch));
	other.add(&[sample_key("late")]).unwrap();
	let before = read_byte_count();
	assert!(own.refresh().unwrap());
	let read = read_byte_count().saturating_sub(before);
	assert!(read < 4_096, "{read} bytes read");
	assert_eq!(own.len(), KEY_COUNT + 1);
}

#[test]
fn compacted_ledger_is_read_whole() {
	let scratch = ScratchStore::new().unwrap();
	let mut own = ledger(&scratch);
	own.add(&[sample_key("oldest")]).unwrap();
	assert!(!own.refresh().unwrap());
	let kept_list = [sample_key("kept"), sample_key("new")];
	let copy = path(&scratch).with_extension("copy");
	let filled = [kept_list, kept_list, kept_list].concat();
	fs::write(
		&copy,
		filled
			.iter()
			.flat_map(|key| key.to_byte_array())
			.collect::<Vec<u8>>(),
	)
	.unwrap();
	fs::rename(&copy, path(&scratch)).unwrap();
	assert!(own.refresh().unwrap());
	assert!(kept_list.iter().all(|key| own.contains(key)));
	assert!(!own.contains(&sample_key("oldest")));
	assert!(own.len() < LEDGER_LIMIT);
}

#[test]
fn ledger_rewritten_in_place_is_read_whole() {
	let scratch = ScratchStore::new().unwrap();
	let mut own = ledger(&scratch);
	own.add(&[sample_key("first")]).unwrap();
	assert!(!own.refresh().unwrap());
	let name_list = ["a", "b", "c", "d"];
	let content: Vec<u8> = name_list
		.iter()
		.flat_map(|name| sample_key(name).to_byte_array())
		.collect();
	fs::write(path(&scratch), &content).unwrap();
	assert!(own.refresh().unwrap());
	assert_eq!(own.len(), name_list.len());
	assert!(name_list.iter().all(|name| own.contains(&sample_key(name))));
}

#[test]
fn removed_ledger_leaves_nothing_known() {
	let scratch = ScratchStore::new().unwrap();
	let mut own = ledger(&scratch);
	own.add(&[sample_key("first")]).unwrap();
	let _size = scratch.store.clear().unwrap();
	assert!(own.refresh().unwrap());
	assert!(own.is_empty());
	own.add(&[sample_key("first")]).unwrap();
	assert_eq!(ledger(&scratch).len(), 1);
}

#[test]
fn unreadable_ledger_keeps_what_was_known() {
	let scratch = ScratchStore::new().unwrap();
	let mut own = ledger(&scratch);
	own.add(&[sample_key("first")]).unwrap();
	set_mode(&path(&scratch), 0o000);
	let error = own.refresh().unwrap_err();
	assert_eq!(error.kind(), ErrorKind::PermissionDenied);
	assert!(own.contains(&sample_key("first")));
	set_mode(&path(&scratch), 0o600);
	assert!(!own.refresh().unwrap());
}

fn step() -> impl Strategy<Value = Step> {
	prop_oneof![
		1 => (1..16_usize).prop_map(Step::Tear),
		3 => Just(Step::Refresh),
		6 => (0..2_usize, prop::collection::vec(any::<u8>(), 1..4))
			.prop_map(|(writer, name_list)| Step::Write(writer, name_list)),
	]
}

proptest! {
	#![proptest_config(fixed_seed())]

	#[test]
	fn refreshed_ledger_knows_what_a_new_load_knows(
		step_list in prop::collection::vec(step(), 1..24),
	) {
		let scratch = ScratchStore::new().unwrap();
		let mut writer_list = [ledger(&scratch), ledger(&scratch)];
		for step in step_list {
			match step {
				Step::Refresh => {
					let _has_changed = writer_list[0].refresh().unwrap();
				}
				Step::Tear(byte_count) => {
					let file = File::options().append(true).open(path(&scratch));
					if let Ok(mut open) = file {
						open.write_all(&vec![0; byte_count]).unwrap();
					}
				}
				Step::Write(writer, name_list) => {
					let key_list: Vec<Key> = name_list
						.iter()
						.map(|name| sample_key(&name.to_string()))
						.collect();
					writer_list[writer].add(&key_list).unwrap();
				}
			}
		}
		let _has_changed = writer_list[0].refresh().unwrap();
		let loaded = ledger(&scratch);
		prop_assert_eq!(writer_list[0].len(), loaded.len());
		for name in 0..=u8::MAX {
			let key = sample_key(&name.to_string());
			prop_assert_eq!(writer_list[0].contains(&key), loaded.contains(&key));
		}
	}
}

#[test]
fn replaced_ledger_that_agrees_at_the_last_read_key_is_read_whole() {
	let scratch = ScratchStore::new().unwrap();
	let mut own = ledger(&scratch);
	own.add(&[sample_key("oldest")]).unwrap();
	assert!(!own.refresh().unwrap());
	let mut content = fs::read(path(&scratch)).unwrap();
	content[..Key::BYTE_COUNT].copy_from_slice(&sample_key("kept").to_byte_array());
	content.extend_from_slice(&sample_key("new").to_byte_array());
	let copy = path(&scratch).with_extension("copy");
	fs::write(&copy, content).unwrap();
	fs::rename(&copy, path(&scratch)).unwrap();
	assert!(own.refresh().unwrap());
	assert!(own.contains(&sample_key("kept")));
	assert!(!own.contains(&sample_key("oldest")));
}
