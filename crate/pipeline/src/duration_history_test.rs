use std::fs;
use std::path::Path;
use std::time::Duration;

use tempfile::tempdir;

use crate::{DurationHistory, TaskId};

fn seconds(count: u64) -> Duration {
	Duration::from_secs(count)
}

#[test]
fn no_history_has_no_typical() {
	assert_eq!(
		DurationHistory::default().typical(&TaskId::new("lint")),
		None
	);
}

#[test]
fn typical_is_median_of_last_ten() {
	let id = TaskId::new("lint");
	let mut history = DurationHistory::default();
	for count in [900_u64, 900, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] {
		history.record_success(&id, seconds(count));
	}
	assert_eq!(history.typical(&id), Some(seconds(6)));
}

#[test]
fn typical_of_one_success_is_that_success() {
	let id = TaskId::new("lint");
	let mut history = DurationHistory::default();
	history.record_success(&id, seconds(4));
	assert_eq!(history.typical(&id), Some(seconds(4)));
}

#[test]
fn typical_is_per_task() {
	let mut history = DurationHistory::default();
	history.record_success(&TaskId::new("lint"), seconds(4));
	assert_eq!(history.typical(&TaskId::new("test")), None);
}

#[test]
fn missing_file_loads_empty() {
	let dir = tempdir().expect("tempdir");
	let history = DurationHistory::load(&dir.path().join("duration.json")).expect("load");
	assert_eq!(history.typical(&TaskId::new("lint")), None);
}

#[test]
fn corrupt_file_loads_empty() {
	let dir = tempdir().expect("tempdir");
	let path = dir.path().join("duration.json");
	fs::write(&path, b"{not json").expect("write");
	let history = DurationHistory::load(&path).expect("load");
	assert_eq!(history.typical(&TaskId::new("lint")), None);
}

#[test]
fn unreadable_file_fails_to_load() {
	let dir = tempdir().expect("tempdir");
	drop(DurationHistory::load(dir.path()).unwrap_err());
}

#[test]
fn saved_history_loads_back() {
	let dir = tempdir().expect("tempdir");
	let path = dir.path().join("state").join("duration.json");
	let id = TaskId::new("lint");
	let mut history = DurationHistory::default();
	history.record_success(&id, seconds(7));
	history.save(&path).expect("save");
	let loaded = DurationHistory::load(&path).expect("load");
	assert_eq!(loaded.typical(&id), Some(seconds(7)));
}

#[test]
fn save_replaces_the_previous_file() {
	let dir = tempdir().expect("tempdir");
	let path = dir.path().join("duration.json");
	let id = TaskId::new("lint");
	let mut history = DurationHistory::default();
	history.record_success(&id, seconds(7));
	history.save(&path).expect("save");
	history.record_success(&id, seconds(9));
	history.save(&path).expect("save again");
	let entry_count = fs::read_dir(dir.path()).expect("read_dir").count();
	assert_eq!(entry_count, 1);
}

#[test]
fn save_without_parent_fails() {
	let history = DurationHistory::default();
	drop(history.save(Path::new("/")).unwrap_err());
}

fn load_json(json: &str) -> DurationHistory {
	let dir = tempdir().expect("tempdir");
	let path = dir.path().join("duration.json");
	fs::write(&path, json).expect("write");
	DurationHistory::load(&path).expect("load")
}

#[test]
fn empty_list_in_file_is_no_history() {
	let history = load_json(r#"{"took_list":{"lint":[]}}"#);
	assert_eq!(history.typical(&TaskId::new("lint")), None);
}

#[test]
fn file_over_ten_uses_last_ten() {
	let entry_list = [900_u64, 900, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
		.map(|count| format!(r#"{{"secs":{count},"nanos":0}}"#))
		.join(",");
	let history = load_json(&format!(r#"{{"took_list":{{"lint":[{entry_list}]}}}}"#));
	assert_eq!(history.typical(&TaskId::new("lint")), Some(seconds(6)));
}

#[test]
fn save_under_a_file_fails() {
	let dir = tempdir().expect("tempdir");
	let blocker = dir.path().join("blocker");
	fs::write(&blocker, "").expect("write");
	let history = DurationHistory::default();
	drop(
		history
			.save(&blocker.join("state").join("duration.json"))
			.unwrap_err(),
	);
}

#[test]
fn save_onto_a_directory_fails() {
	let dir = tempdir().expect("tempdir");
	let path = dir.path().join("duration.json");
	fs::create_dir_all(&path).expect("create_dir_all");
	let history = DurationHistory::default();
	drop(history.save(&path).unwrap_err());
}

#[test]
fn save_into_proc_self_fails_on_linux() {
	let history = DurationHistory::default();
	drop(
		history
			.save(Path::new("/proc/self/duration.json"))
			.unwrap_err(),
	);
}
