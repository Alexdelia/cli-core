use std::io;
use std::sync::mpsc;

use nix::sys::signal::{SigSet, Signal};

use super::prompt_thread::answered_on_thread;

#[test]
fn answer_comes_back_from_the_thread() {
	let answer = answered_on_thread(|| Ok(true), &|| false);
	assert_eq!(format!("{answer:?}"), "Ok(true)");
}

#[test]
fn prompt_thread_blocks_handled_signals() {
	let mask = answered_on_thread(
		|| SigSet::thread_get_mask().map_err(io::Error::from),
		&|| false,
	)
	.unwrap();
	for blocked in [
		Signal::SIGWINCH,
		Signal::SIGCHLD,
		Signal::SIGTERM,
		Signal::SIGHUP,
	] {
		assert!(mask.contains(blocked), "{blocked:?}");
	}
	assert!(!mask.contains(Signal::SIGINT));
}

#[test]
fn interrupted_error_is_interrupted() {
	let answer = answered_on_thread(
		|| Err::<bool, _>(io::Error::from(io::ErrorKind::Interrupted)),
		&|| false,
	);
	assert_eq!(format!("{answer:?}"), "Err(Interrupted)");
}

#[test]
fn wait_goes_on_until_the_answer() {
	let (release, wait) = mpsc::channel::<()>();
	let answer = answered_on_thread(
		move || wait.recv().map(|()| true).map_err(io::Error::other),
		&|| release.send(()).is_err(),
	);
	assert_eq!(format!("{answer:?}"), "Ok(true)");
}

#[test]
fn interrupt_abandons_the_prompt() {
	let (release, wait) = mpsc::channel::<()>();
	let answer = answered_on_thread(
		move || wait.recv().map(|()| true).map_err(io::Error::other),
		&|| true,
	);
	assert_eq!(format!("{answer:?}"), "Err(Interrupted)");
	drop(release);
}

#[test]
fn stopped_thread_is_a_broken_pipe() {
	let answer = answered_on_thread(|| -> io::Result<bool> { panic!("stopped") }, &|| false);
	assert_eq!(format!("{answer:?}"), "Err(Io(Kind(BrokenPipe)))");
}
