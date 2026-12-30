use std::env;
use std::process;
use std::process::Stdio;

use rustix::io::Errno;
use tokio::process::{Child, Command};

use super::live_process::{LiveProcess, ProcessIdentity};
use super::own_child::{AT_ONCE, OwnChild, PATIENCE, patience_after, reap, wait_ended};

const END_PROBE_LIMIT: usize = 20;

fn ended_child() -> (Child, ProcessIdentity) {
	let child = Command::new(env::current_exe().unwrap())
		.args(["--exact", "no such test"])
		.stdout(Stdio::null())
		.spawn()
		.unwrap();
	let pid = child.id().unwrap();
	let identity = OwnChild::read(pid).unwrap().process.identity;
	for _ in 0..END_PROBE_LIMIT {
		if OwnChild::read(pid).unwrap().has_ended {
			break;
		}
		wait_ended(&[identity], PATIENCE);
	}
	(child, identity)
}

#[tokio::test]
async fn end_of_a_child_is_taken_by_its_identity() {
	let (mut child, identity) = ended_child();
	reap(identity);
	let taken = child.wait().await.unwrap_err();
	assert_eq!(Errno::from_io_error(&taken), Some(Errno::CHILD));
}

#[tokio::test]
async fn end_of_a_child_that_took_the_id_of_another_is_left_to_its_owner() {
	let (mut child, identity) = ended_child();
	reap(ProcessIdentity {
		start_time: identity.start_time.wrapping_add(1),
		..identity
	});
	assert_eq!(child.wait().await.unwrap().code(), Some(0_i32));
}

#[test]
fn wait_for_a_process_that_goes_on_has_an_end() {
	let own = LiveProcess::read(process::id()).unwrap().identity;
	wait_ended(&[own, own], AT_ONCE);
	assert!(!OwnChild::read(process::id()).unwrap().has_ended);
}

#[test]
fn child_that_is_gone_is_not_read() {
	assert_eq!(OwnChild::read(u32::MAX), None);
	assert!(!OwnChild::read(process::id()).unwrap().has_ended);
}

#[test]
fn patience_ends_with_the_first_process_that_goes_on() {
	assert_eq!(patience_after(true, PATIENCE), PATIENCE);
	assert_eq!(patience_after(false, PATIENCE), AT_ONCE);
}
