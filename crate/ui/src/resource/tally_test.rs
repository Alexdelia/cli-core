use crate::resource::tally;
use crate::test_support::shown::{ansi, line_of};
use crate::{Fragment, GlyphMode, Markup, Serializer as _, THEME};

fn colored(fragment: Fragment) -> String {
	ansi(GlyphMode::Ascii, fragment)
}

#[test]
fn passed_is_green_failed_red_total_default() {
	assert_eq!(colored(tally::passed(4)), "\x1b[32m4\x1b[0m");
	assert_eq!(colored(tally::failed(1)), "\x1b[31m1\x1b[0m");
	assert_eq!(colored(tally::total(5)), "5");
}

#[test]
fn zero_count_is_dim() {
	for zero in [tally::passed(0), tally::failed(0), tally::total(0)] {
		assert_eq!(colored(zero), "\x1b[2m0\x1b[0m");
	}
}

#[test]
fn each_count_has_its_tag() {
	let line = line_of(vec![tally::passed(4), tally::failed(1), tally::total(5)]);
	assert_eq!(
		Markup::new(&THEME).line(&line),
		"{tally}4{/}{tally}1{/}{tally}5{/}"
	);
}
