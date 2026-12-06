use std::time::Duration;

use crate::{Estimate, estimate_from};

#[test]
fn no_history_is_unknown() {
	assert_eq!(estimate_from(None, Duration::ZERO), Estimate::Unknown);
}

#[test]
fn under_one_second_is_short() {
	let typical = Some(Duration::from_millis(999));
	assert_eq!(estimate_from(typical, Duration::ZERO), Estimate::Short);
}

#[test]
fn one_second_has_a_remaining() {
	let typical = Some(Duration::from_secs(1));
	assert_eq!(
		estimate_from(typical, Duration::from_millis(400)),
		Estimate::Remaining(Duration::from_millis(600))
	);
}

#[test]
fn remaining_never_negative() {
	let typical = Some(Duration::from_secs(5));
	assert_eq!(
		estimate_from(typical, Duration::from_secs(9)),
		Estimate::Remaining(Duration::ZERO)
	);
}
