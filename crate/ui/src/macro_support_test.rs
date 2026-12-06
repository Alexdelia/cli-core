use crate::Fragment;
use crate::macro_support::{accepts, interleave};
use crate::test_support::demo_leaf::DemoState;

#[test]
fn accepts_matching_placeholder_count_only() {
	assert!(accepts("", 0));
	assert!(accepts("a {} b {{ c }} {}", 2));
	assert!(!accepts("a {}", 0));
	assert!(!accepts("a", 1));
	assert!(!accepts("a { b", 0));
	assert!(!accepts("a } b", 0));
	assert!(!accepts("a {", 0));
	assert!(!accepts("{x}", 0));
}

#[test]
fn prose_macro_rejects_argument_count_mismatch() {
	assert!(!accepts("a {} {}", 1));
	assert!(!accepts("a {}", 2));
	assert!(accepts("a {} {}", 2));
}

#[test]
#[should_panic(expected = "prose format needs one fragment argument per placeholder")]
fn interleave_rejects_missing_argument() {
	drop(interleave("a {}", []));
}

#[test]
#[should_panic(expected = "prose format needs one fragment argument per placeholder")]
fn interleave_rejects_extra_argument() {
	drop(interleave("a", [Fragment::from(DemoState::Ok)]));
}

#[test]
#[should_panic(expected = "prose format needs one fragment argument per placeholder")]
fn interleave_rejects_stray_brace() {
	drop(interleave("a {", []));
}
