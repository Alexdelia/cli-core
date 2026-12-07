use super::ProcError;

#[test]
fn an_unrecorded_error_keeps_the_argv_it_was_built_with() {
	let error = ProcError::Unrecorded {
		argv: vec!["demo".to_owned(), "build".to_owned()],
	};
	assert_eq!(error.clone(), error);
	assert_ne!(error, ProcError::Cancelled);
}

#[test]
fn a_broken_log_is_not_a_cancellation() {
	assert_ne!(ProcError::LogBroken, ProcError::Cancelled);
}
