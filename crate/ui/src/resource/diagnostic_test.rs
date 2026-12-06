use serde_json::json;

use crate::FragmentFlag;
use crate::resource::diagnostic::{diagnostic, untouched};
use crate::test_support::shown::{markup, plain};

#[test]
fn located_diagnostic_is_path_line_message() {
	assert_eq!(
		plain(diagnostic(Some("a/b.py"), Some(3), "bad")),
		"a/b.py:3: bad"
	);
	assert_eq!(
		markup(diagnostic(Some("a/b.py"), Some(3), "bad")),
		"{diagnostic}a/b.py:3: bad{/}"
	);
}

#[test]
fn file_diagnostic_has_no_line() {
	assert_eq!(
		plain(diagnostic(Some("a/b.py"), None, "would reformat")),
		"a/b.py: would reformat"
	);
}

#[test]
fn diagnostic_without_path_is_its_message() {
	assert_eq!(
		plain(diagnostic(None, None, "tool crashed")),
		"tool crashed"
	);
	assert_eq!(
		markup(diagnostic(None, None, "tool crashed")),
		"{diagnostic}tool crashed{/}"
	);
}

#[test]
fn control_character_stays_visible() {
	assert_eq!(
		plain(diagnostic(Some("a\nb"), Some(1), "x\x1b[31m")),
		"a\\nb:1: x\\e[31m"
	);
}

#[test]
fn diagnostic_keeps_its_wire_shape() {
	assert_eq!(
		diagnostic(Some("a.py"), Some(2), "m").value(),
		&json!({"path": "a.py", "line": 2_u32, "message": "m"})
	);
	assert_eq!(
		diagnostic(None, None, "m").value(),
		&json!({"message": "m"})
	);
}

#[test]
fn diagnostic_kind_is_in_the_flag() {
	assert_eq!(
		diagnostic(None, None, "m").flag(),
		FragmentFlag::Diagnostic { untouched: false }
	);
	let untouched = untouched(Some("a.py"), Some(2), "m");
	assert_eq!(
		untouched.flag(),
		FragmentFlag::Diagnostic { untouched: true }
	);
	assert_eq!(
		untouched.value(),
		&json!({"path": "a.py", "line": 2_u32, "message": "m"})
	);
	assert_eq!(plain(untouched), "a.py:2: m");
}
