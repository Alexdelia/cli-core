use std::future::pending;

use pipeline::StopSignal;

use crate::scheduler::cancellation::acquire_future;
use crate::scheduler::resource_state::AcquireError;
use crate::scheduler::test_support::work_key;

#[tokio::test]
async fn a_stopped_acquire_reports_cancelled() {
	let (switch, stop) = StopSignal::pair();
	switch.stop();
	let message = acquire_future(Box::pin(pending()), work_key("job", "a"), stop).await;
	assert_eq!(message.key, work_key("job", "a"));
	assert_eq!(message.result.unwrap_err(), AcquireError::Cancelled);
}
