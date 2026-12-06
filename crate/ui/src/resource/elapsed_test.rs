use std::time::Duration;

use crate::GlyphMode;
use crate::resource::elapsed;
use crate::test_support::shown::{ansi, markup, plain};

#[test]
fn elapsed_is_cut_to_whole_second() {
	let table = [
		(0, "0s"),
		(999, "0s"),
		(1000, "1s"),
		(3412, "3s"),
		(59_999, "59s"),
		(60_000, "1m 00s"),
		(62_999, "1m 02s"),
		(4_500_000, "75m 00s"),
	];
	for (millisecond, expected) in table {
		assert_eq!(
			plain(elapsed(Duration::from_millis(millisecond))),
			expected,
			"{millisecond}ms"
		);
	}
}

#[test]
fn elapsed_keeps_the_duration_hue_per_unit() {
	assert_eq!(
		ansi(GlyphMode::Ascii, elapsed(Duration::from_millis(62_400))),
		"\x1b[33m\x1b[1m1\x1b[0m\x1b[33m\x1b[2mm\x1b[0m \x1b[34m\x1b[1m02\x1b[0m\x1b[34m\x1b[2ms\x1b[0m"
	);
	assert_eq!(
		ansi(GlyphMode::Ascii, elapsed(Duration::from_millis(400))),
		"\x1b[34m\x1b[1m0\x1b[0m\x1b[34m\x1b[2ms\x1b[0m"
	);
}

#[test]
fn elapsed_markup_is_its_own_leaf() {
	assert_eq!(
		markup(elapsed(Duration::from_millis(3412))),
		"{elapsed}3s{/}"
	);
}
