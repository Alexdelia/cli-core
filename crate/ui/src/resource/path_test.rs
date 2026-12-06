use std::path::Path;

use super::path::file;
use crate::test_support::shown::plain;

#[test]
fn path_with_newline_stays_one_line() {
	assert_eq!(
		plain(file(Path::new("/tmp/a\nb\x1b[31m"))),
		"/tmp/a\\nb\\e[31m"
	);
}
