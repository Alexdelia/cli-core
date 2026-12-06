use std::io;

use super::recorded::recorded;

#[test]
fn recorded_of_a_missing_run_is_not_found() {
	let tmp = tempfile::tempdir().unwrap();
	let error = recorded(&tmp.path().join("gone")).unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::NotFound);
}
