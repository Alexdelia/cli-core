use proc::test_support::debug_record::debug_list;
use proc::{ChildEvent, Runner as _, Signal};
use ui::ChildExit;

use crate::real_session::{REAL, bash, real_session};
use crate::replaced_launcher::{LauncherStyle, inner_marker, passes_behind};

const INNER_TEST: &str = "early_signal::signal_before_the_session_exists";

#[test]
#[ignore = "child of signal_before_setsid_ends_the_launcher, which puts a slow setsid on its PATH"]
fn signal_before_the_session_exists() {
	let Some(marker) = inner_marker() else {
		return;
	};
	let script = format!("touch '{}'; exec sleep 37", marker.display());
	let run = real_session(async |session| {
		let mut child = REAL.spawn(&bash(&script), None, session.clock()).unwrap();
		let pid = child.pid().expect("no child pid");
		child.signal(Signal::Terminate).unwrap();
		let mut exit = None;
		while let Some(event) = child.next().await {
			if let ChildEvent::Exited(status) = event {
				exit = status;
			}
		}
		(pid, exit)
	});
	let (pid, exit) = run.value;
	assert_eq!(exit, Some(ChildExit::Signal(15)));
	assert!(!marker.exists());
	let sent = (
		"proc::real::process_child".to_owned(),
		format!("signal sent to the launcher before its session signal=Terminate pid={pid}"),
	);
	assert!(
		debug_list(&run.record_list).contains(&sent),
		"{:?}",
		debug_list(&run.record_list)
	);
}

#[test]
fn signal_before_setsid_ends_the_launcher() {
	passes_behind(&LauncherStyle::Slow, INNER_TEST);
}
