use super::group_order::child_group_first;
use super::live_process::LiveProcess;
use crate::test_support::fake_process_table::live;

const SESSION: u32 = 100;

fn grouped(pid: u32, parent: u32, group: u32) -> LiveProcess {
	LiveProcess {
		group,
		..live(pid, parent, SESSION)
	}
}

#[test]
fn group_of_a_child_comes_before_the_group_of_its_parent() {
	let process_list = [
		grouped(100, 10, 100),
		grouped(101, 100, 101),
		grouped(102, 101, 102),
		grouped(103, 102, 100),
	];
	assert_eq!(child_group_first(&process_list[..3]), [102, 101, 100]);
}

#[test]
fn child_with_a_lower_number_than_its_parent_still_comes_first() {
	let process_list = [grouped(7, 100, 7), grouped(100, 10, 100), grouped(8, 7, 8)];
	assert_eq!(child_group_first(&process_list), [8, 7, 100]);
}

#[test]
fn deep_process_never_moves_its_group_before_the_group_of_a_child() {
	let process_list = [
		grouped(100, 10, 100),
		grouped(101, 100, 101),
		grouped(102, 100, 100),
		grouped(103, 102, 100),
	];
	assert_eq!(child_group_first(&process_list), [101, 100]);
}

#[test]
fn group_of_an_adopted_process_comes_before_the_group_that_holds_it() {
	let process_list = [
		grouped(5, 1, 101),
		grouped(100, 10, 100),
		grouped(101, 100, 101),
	];
	assert_eq!(child_group_first(&process_list), [101, 100]);
}

#[test]
fn groups_that_are_parents_of_each_other_are_all_named_once() {
	let process_list = [
		grouped(100, 10, 100),
		grouped(101, 100, 101),
		grouped(102, 101, 100),
	];
	assert_eq!(child_group_first(&process_list), [100, 101]);
	assert_eq!(child_group_first(&[]), Vec::<u32>::new());
}
