use super::close_state::CloseState;
use super::close_verdict::CloseVerdict;
use super::queue_budget::QueueBudget;

fn close_state() -> CloseState {
	CloseState::new(QueueBudget::new(1))
}

#[test]
fn abandon_implies_failure() {
	let state = close_state();
	assert!(!state.abandoned());
	assert!(state.abandon());
	assert!(state.abandoned());
	assert_eq!(state.summarize(), CloseVerdict::new(true, true));
}

#[test]
fn nothing_is_raised_once_summarized() {
	let state = close_state();
	assert_eq!(state.summarize(), CloseVerdict::new(false, false));
	assert!(!state.fail());
	assert!(!state.abandon());
	assert!(!state.abandoned());
}

#[test]
fn failure_alone_is_not_an_abandon() {
	let state = close_state();
	assert!(state.fail());
	let verdict = state.summarize();
	assert!(verdict.failed());
	assert!(!verdict.abandoned());
}
