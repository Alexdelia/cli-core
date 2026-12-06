use std::time::Duration;

use crate::{Estimate, FINISH_WITHIN, keeps_running};

#[test]
fn short_always_finishes() {
	assert!(keeps_running(Estimate::Short, FINISH_WITHIN, false));
}

#[test]
fn unknown_is_stopped() {
	assert!(!keeps_running(Estimate::Unknown, FINISH_WITHIN, false));
}

#[test]
fn remaining_within_finishes() {
	let estimate = Estimate::Remaining(Duration::from_secs(10));
	assert!(keeps_running(estimate, FINISH_WITHIN, false));
}

#[test]
fn remaining_beyond_is_stopped() {
	let estimate = Estimate::Remaining(Duration::from_secs(11));
	assert!(!keeps_running(estimate, FINISH_WITHIN, false));
}

#[test]
fn followed_is_never_stopped() {
	assert!(keeps_running(Estimate::Unknown, FINISH_WITHIN, true));
}
