use futures::future::join;

use crate::Readiness;
use crate::scheduler::ReadinessProbe as _;
use crate::test_support::FakeReadinessProbe;

#[tokio::test]
async fn a_wait_for_entry_resumes_once_the_probe_is_entered() {
	let probe = FakeReadinessProbe::new();
	probe.release("db");
	let ((), result) = join(
		probe.wait_entered("db"),
		probe.wait(Readiness::waiting("db")),
	)
	.await;
	assert_eq!(result, Ok(Readiness::ready("db")));
}
