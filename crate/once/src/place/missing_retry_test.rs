use std::io::{self, ErrorKind};

use super::missing_retry::{RETRY_COUNT, retry_missing};

fn failing_first(count: usize, kind: ErrorKind) -> (io::Result<()>, usize) {
	let mut attempt_count = 0;
	let outcome = retry_missing(|| {
		attempt_count = usize::saturating_add(attempt_count, 1);
		if attempt_count > count {
			Ok(())
		} else {
			Err(kind.into())
		}
	});
	(outcome, attempt_count)
}

#[test]
fn concurrent_removal_is_retried() {
	for kind in [ErrorKind::NotFound, ErrorKind::AlreadyExists] {
		let (outcome, attempt_count) = failing_first(2, kind);
		outcome.unwrap();
		assert_eq!(attempt_count, 3);
	}
}

#[test]
fn other_error_is_returned_at_once() {
	let (outcome, attempt_count) = failing_first(2, ErrorKind::PermissionDenied);
	assert_eq!(outcome.unwrap_err().kind(), ErrorKind::PermissionDenied);
	assert_eq!(attempt_count, 1);
}

#[test]
fn lasting_absence_is_returned_in_the_end() {
	let (outcome, attempt_count) = failing_first(usize::MAX, ErrorKind::NotFound);
	assert_eq!(outcome.unwrap_err().kind(), ErrorKind::NotFound);
	assert_eq!(attempt_count, RETRY_COUNT + 1);
}
