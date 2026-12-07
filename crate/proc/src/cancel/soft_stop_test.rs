use super::soft_stop::SoftStop;
use crate::program::InterruptScope;

#[test]
fn passthrough_terminates_whatever_the_interrupt_scope() {
	for scope in [
		InterruptScope::Group,
		InterruptScope::Leader,
		InterruptScope::LeaderChild,
	] {
		assert_eq!(SoftStop::of(true, scope), SoftStop::Terminate);
	}
	assert_eq!(
		SoftStop::of(false, InterruptScope::Leader),
		SoftStop::InterruptLeader
	);
	assert_eq!(
		SoftStop::of(false, InterruptScope::LeaderChild),
		SoftStop::InterruptLeaderChild
	);
	assert_eq!(
		SoftStop::of(false, InterruptScope::Group),
		SoftStop::Forward
	);
}
