use clock::SystemClock;
use proc::{ChildEvent, Program, Runner as _};
use ui::ChildExit;

use crate::process_exit::still_alive;
use crate::real_session::{REAL, bash, current_thread_runtime};

fn exit_seen_before_its_event(program: &Program) {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	let mut child = REAL.spawn(program, None, &clock).unwrap();
	let pid = i32::try_from(child.pid().unwrap()).unwrap();
	let alive = runtime.block_on(still_alive(&[pid]));
	assert_eq!(alive, Vec::<i32>::new());
	assert!(child.has_exited());
	assert_eq!(child.pid(), None);
	assert_eq!(
		runtime.block_on(child.next()),
		Some(ChildEvent::Exited(Some(ChildExit::Code(4))))
	);
	assert!(child.has_exited());
}

#[test]
fn recorded_child_exit_is_seen_before_its_event() {
	exit_seen_before_its_event(&bash("exit 4"));
}

#[test]
fn attached_child_exit_is_seen_before_its_event() {
	exit_seen_before_its_event(&bash("exit 4").attached());
}

#[test]
fn running_child_has_not_exited() {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	for program in [bash("exec sleep 100"), bash("exec sleep 100").attached()] {
		let mut child = REAL.spawn(&program, None, &clock).unwrap();
		assert!(!child.has_exited());
	}
}
