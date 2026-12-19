use pipeline::StopSignal;

use crate::Readiness;
use crate::scheduler::readiness_state::{ReadinessError, wait_future};
use crate::scheduler::test_support::work_key;
use crate::test_support::{FakeClock, FakeReadinessProbe};

#[tokio::test]
async fn a_stopped_readiness_wait_reports_cancelled() {
	let probe = FakeReadinessProbe::new();
	let clock = FakeClock::new();
	let (switch, stop) = StopSignal::pair();
	switch.stop();
	let message = wait_future(
		Some(&probe),
		&clock,
		work_key("job", "a"),
		Readiness::waiting("db"),
		stop,
		None,
	)
	.await;
	assert_eq!(message.result, Err(ReadinessError::Cancelled));
}
