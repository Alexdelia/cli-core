use jiff::SignedDuration;

use super::TaskGroup;
use crate::event::Record;
use crate::test_support::script;

fn group() -> TaskGroup {
	TaskGroup::new("db", script::started(0, "db").at)
}

#[test]
fn group_admits_its_label_and_its_dash_member() {
	let mut group = group();
	assert!(group.admits(&script::started(1, "db")));
	assert!(group.admits(&script::started(2, "db-migrate")));
	assert!(group.admits(&script::output(2, "line")));
	assert!(!group.admits(&script::started(3, "dbx")));
	assert!(!group.admits(&script::output(3, "line")));
}

#[test]
fn group_refuses_a_record_of_no_task() {
	assert!(!group().admits(&script::info()));
}

#[test]
fn group_refuses_a_task_started_before_its_start() {
	let mut group = group();
	let early = script::started(1, "db");
	let before = Record {
		at: early
			.at
			.checked_sub(SignedDuration::from_millis(1))
			.unwrap(),
		..early
	};
	assert!(!group.admits(&before));
	assert!(!group.admits(&script::output(1, "line")));
}
