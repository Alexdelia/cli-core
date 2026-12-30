use std::fs;
use std::os::unix::fs::symlink;

use super::run_id::RunId;
use super::run_name_list::run_name_list;
use crate::label;
use crate::test_support::event_text::event_text;
use crate::test_support::script;
use crate::test_support::zone::zoned_at;

fn run_name(day: i8, second: i8, pid: u32) -> String {
	RunId::new(zoned_at(day, second), label!("doctor"), pid).to_string()
}

#[test]
fn run_name_list_is_newest_first() {
	let tmp = tempfile::tempdir().unwrap();
	let name_list = [run_name(21, 0, 1), run_name(23, 0, 2), run_name(22, 0, 3)];
	for name in &name_list {
		fs::create_dir_all(tmp.path().join(name)).unwrap();
	}
	symlink(tmp.path().join(&name_list[1]), tmp.path().join("latest")).unwrap();
	fs::write(tmp.path().join("notes.txt"), "").unwrap();
	fs::create_dir_all(tmp.path().join("2026-foreign")).unwrap();
	assert_eq!(
		run_name_list(tmp.path()).unwrap(),
		[1, 2, 0].map(|index| name_list[index].clone())
	);
}

#[test]
fn run_name_list_orders_by_instant_then_name() {
	let tmp = tempfile::tempdir().unwrap();
	let mut bumped = RunId::new(zoned_at(22, 0), label!("doctor"), 7);
	bumped.bump();
	let name_list = [run_name(22, 0, 7), bumped.to_string(), run_name(22, 1, 1)];
	for name in &name_list {
		fs::create_dir_all(tmp.path().join(name)).unwrap();
	}
	assert_eq!(
		run_name_list(tmp.path()).unwrap(),
		[2, 1, 0].map(|index| name_list[index].clone())
	);
}

#[test]
fn run_list_of_one_second_is_ordered_by_number() {
	let tmp = tempfile::tempdir().unwrap();
	let suffixed = |bump_count: u32| {
		let mut id = RunId::new(zoned_at(22, 0), label!("doctor"), 1010);
		for _ in 0..bump_count {
			id.bump();
		}
		id.to_string()
	};
	let name_list = [suffixed(9), suffixed(1), suffixed(0), run_name(22, 0, 991)];
	for name in &name_list {
		fs::create_dir_all(tmp.path().join(name)).unwrap();
	}
	assert_eq!(run_name_list(tmp.path()).unwrap(), name_list);
}

#[test]
fn run_list_of_one_second_mixes_every_process() {
	let tmp = tempfile::tempdir().unwrap();
	let name_list = [(label!("check"), 12), (label!("exec"), 9), (label!("a"), 8)]
		.map(|(process, pid)| RunId::new(zoned_at(22, 0), process, pid).to_string());
	for name in &name_list {
		fs::create_dir_all(tmp.path().join(name)).unwrap();
	}
	assert_eq!(run_name_list(tmp.path()).unwrap(), name_list);
}

#[test]
fn process_id_that_starts_over_does_not_hide_the_newest_run() {
	let tmp = tempfile::tempdir().unwrap();
	let name_list = [run_name(22, 0, 310), run_name(22, 0, 0x003F_FFFF)];
	for (name, millisecond) in name_list.iter().zip([900, 100]) {
		let run_dir = tmp.path().join(name);
		fs::create_dir_all(&run_dir).unwrap();
		let started = script::timed(millisecond, script::run_started(None));
		fs::write(run_dir.join("events.jsonl"), event_text(&[started])).unwrap();
	}
	assert_eq!(run_name_list(tmp.path()).unwrap(), name_list);
}

#[test]
fn run_name_list_of_missing_root_is_error() {
	let missing = tempfile::tempdir().unwrap().path().join("missing");
	let _refused = run_name_list(&missing).unwrap_err();
	assert!(!missing.exists());
}
