use std::time::Duration;

use serde_json::json;

use crate::GlyphMode;
use crate::resource::duration;
use crate::test_support::shown::{ansi, plain};

#[test]
fn duration_format() {
	let table = [
		(0, "0ms"),
		(340, "340ms"),
		(1250, "1s 250ms"),
		(2999, "2s 999ms"),
		(3000, "3s"),
		(59_999, "59s"),
		(62_000, "1m 02s"),
		(4_500_000, "75m 00s"),
	];
	for (millisecond, expected) in table {
		assert_eq!(
			plain(duration(Duration::from_millis(millisecond))),
			expected,
			"{millisecond}ms"
		);
	}
}

#[test]
fn duration_ansi_minute() {
	assert_eq!(
		ansi(GlyphMode::Ascii, duration(Duration::from_secs(62))),
		"\x1b[33m\x1b[1m1\x1b[0m\x1b[33m\x1b[2mm\x1b[0m \x1b[34m\x1b[1m02\x1b[0m\x1b[34m\x1b[2ms\x1b[0m"
	);
}

#[test]
fn duration_ansi_second_and_millisecond() {
	assert_eq!(
		ansi(GlyphMode::Ascii, duration(Duration::from_millis(1250))),
		"\x1b[34m\x1b[1m1\x1b[0m\x1b[34m\x1b[2ms\x1b[0m \x1b[36m\x1b[1m250\x1b[0m\x1b[36m\x1b[2mms\x1b[0m"
	);
}

#[test]
fn duration_beyond_u64_millisecond_saturates() {
	assert_eq!(duration(Duration::MAX).value(), &json!(u64::MAX));
}
