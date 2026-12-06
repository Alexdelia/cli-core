use crate::StopSignal;

#[tokio::test]
async fn signal_is_not_stopped_until_the_switch_stops() {
	let (switch, signal) = StopSignal::pair();
	assert!(!signal.is_stopped());
	switch.stop();
	assert!(signal.is_stopped());
	signal.stopped().await;
}

#[tokio::test]
async fn every_clone_sees_the_stop() {
	let (switch, signal) = StopSignal::pair();
	let clone = signal.clone();
	switch.stop();
	clone.stopped().await;
	assert!(clone.is_stopped());
}

#[tokio::test]
async fn dropped_switch_releases_a_waiting_signal() {
	let (switch, signal) = StopSignal::pair();
	drop(switch);
	signal.stopped().await;
}

#[test]
fn dropped_switch_makes_the_signal_stopped() {
	let (switch, signal) = StopSignal::pair();
	drop(switch);
	assert!(signal.is_stopped());
}
