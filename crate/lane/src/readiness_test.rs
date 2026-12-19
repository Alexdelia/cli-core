use crate::{Readiness, ReadinessState};

#[test]
fn a_waiting_readiness_becomes_ready_once_marked() {
	let mut readiness = Readiness::waiting("db");
	assert!(!readiness.is_ready());
	readiness.mark_ready();
	assert!(readiness.is_ready());
	assert_eq!(readiness.state(), &ReadinessState::Ready);
	assert!(!Readiness::failed("db", "down").is_ready());
}
