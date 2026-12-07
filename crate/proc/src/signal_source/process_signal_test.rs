use std::pin::pin;

use clock::ManualClock;
use rustix::process::{Signal, getpid, kill_process};
use tokio::signal::unix::SignalKind;
use ui::test_support::run_input::at;

use super::ProcessSignal;
use crate::signal_source::{Interrupt, SignalSource as _};
use crate::test_support::poll_once::poll_once;

#[tokio::test]
async fn forbidden_signal_fails_listen() {
	let kill = SignalKind::from_raw(9);
	assert!(ProcessSignal::listen_list(&[(kill, Interrupt::Terminate)]).is_err());
}

#[tokio::test]
async fn listen_reports_a_received_hangup() {
	let clock = ManualClock::at(at(0));
	let mut stream = ProcessSignal.listen(&clock).unwrap();
	assert_eq!(poll_once(pin!(stream.next())), None);
	kill_process(getpid(), Signal::HUP).unwrap();
	assert_eq!(stream.next().await, Some(Interrupt::Hangup));
}

#[tokio::test]
async fn window_change_reports_a_received_resize() {
	let clock = ManualClock::at(at(0));
	let mut stream = ProcessSignal.window_change(&clock).unwrap();
	kill_process(getpid(), Signal::WINCH).unwrap();
	assert_eq!(stream.next().await, Some(()));
}
