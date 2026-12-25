use std::io::{self, ErrorKind};

use super::claim::{CLAIM_COUNT, claimed};

type Outcome<T> = Result<T, ErrorKind>;

fn claimed_with(
	taken_list: &[Outcome<bool>],
	is_held: Outcome<bool>,
) -> (Outcome<Option<&'static str>>, usize) {
	let mut attempt_count = 0;
	let outcome = claimed(
		|| {
			let taken = taken_list.get(attempt_count).copied().unwrap_or(Ok(false));
			attempt_count = usize::saturating_add(attempt_count, 1);
			taken
				.map(|is_taken| is_taken.then_some("lock"))
				.map_err(io::Error::from)
		},
		|| is_held.map_err(io::Error::from),
	);
	(outcome.map_err(|error| error.kind()), attempt_count)
}

#[test]
fn free_lock_is_claimed_at_once() {
	assert_eq!(claimed_with(&[Ok(true)], Ok(false)), (Ok(Some("lock")), 1));
}

#[test]
fn held_lock_is_refused_at_once() {
	assert_eq!(claimed_with(&[], Ok(true)), (Ok(None), 1));
}

#[test]
fn passing_probe_of_another_process_never_looks_like_a_lead() {
	let taken_list = [Ok(false), Ok(false), Ok(true)];
	assert_eq!(claimed_with(&taken_list, Ok(false)), (Ok(Some("lock")), 3));
}

#[test]
fn endless_probe_is_given_up() {
	assert_eq!(claimed_with(&[], Ok(false)), (Ok(None), CLAIM_COUNT));
}

#[test]
fn error_is_returned_at_once() {
	let full = ErrorKind::StorageFull;
	assert_eq!(claimed_with(&[Err(full)], Ok(false)), (Err(full), 1));
	assert_eq!(claimed_with(&[], Err(full)), (Err(full), 1));
}
