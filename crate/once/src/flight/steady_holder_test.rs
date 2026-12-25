use std::io::{self, ErrorKind};

use super::FlightHolder;
use super::steady_holder::{PROBE_COUNT, STEADY_COUNT, steady_holder};
use crate::test_support::sample_run;

const UNNAMED: Option<FlightHolder> = Some(FlightHolder::Unnamed);

type Outcome = Result<Option<FlightHolder>, ErrorKind>;

fn named(label: &str) -> FlightHolder {
	FlightHolder::Named(sample_run(label))
}

fn steady_after(outcome_at: &dyn Fn(usize) -> Outcome) -> (Outcome, usize) {
	let mut probe_count = 0;
	let steady = steady_holder(|| {
		let outcome = outcome_at(probe_count);
		probe_count = usize::saturating_add(probe_count, 1);
		outcome.map_err(io::Error::from)
	});
	(steady.map_err(|error| error.kind()), probe_count)
}

fn steady_then(
	first_list: &[Option<FlightHolder>],
	rest: Option<&FlightHolder>,
) -> (Outcome, usize) {
	steady_after(&|index| {
		Ok(first_list
			.get(index)
			.cloned()
			.unwrap_or_else(|| rest.cloned()))
	})
}

#[test]
fn free_flight_has_no_holder_at_once() {
	assert_eq!(steady_then(&[], None), (Ok(None), 1));
}

#[test]
fn holder_that_stays_the_same_is_the_holder() {
	for holder in [Some(named("lead")), UNNAMED] {
		assert_eq!(
			steady_then(&[], holder.as_ref()),
			(Ok(holder), STEADY_COUNT)
		);
	}
}

#[test]
fn crashed_run_seen_while_a_free_flight_is_cleared_names_no_one() {
	let crashed = Some(named("crashed"));
	assert_eq!(
		steady_then(&[crashed.clone(), crashed], None),
		(Ok(None), 3)
	);
}

#[test]
fn crashed_run_seen_before_the_next_lead_wrote_its_own_is_not_the_holder() {
	let crashed = Some(named("crashed"));
	let next = named("next");
	assert_eq!(
		steady_then(&[crashed.clone(), crashed, UNNAMED], Some(&next)),
		(Ok(Some(next)), STEADY_COUNT + 3)
	);
}

#[test]
fn holder_that_always_changes_is_unnamed() {
	assert_eq!(
		steady_after(&|index| Ok(Some(named(&index.to_string())))),
		(Ok(UNNAMED), PROBE_COUNT)
	);
}

#[test]
fn error_is_returned_at_once() {
	let denied = ErrorKind::PermissionDenied;
	assert_eq!(steady_after(&|_| Err(denied)), (Err(denied), 1));
	let denied_later = |index| {
		if index == 0 {
			Ok(Some(named("lead")))
		} else {
			Err(denied)
		}
	};
	assert_eq!(steady_after(&denied_later), (Err(denied), 2));
}
