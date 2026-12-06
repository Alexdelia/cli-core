use std::time::Duration;

use serde_json::json;

use crate::GlyphMode;
use crate::resource::{AgeSecond, age};
use crate::test_support::shown::{ansi, markup, plain};

fn colored(second: u64) -> String {
	ansi(GlyphMode::Ascii, age(Duration::from_secs(second)))
}

#[test]
fn age_unit_boundaries() {
	let table = [
		(0, "0s ago"),
		(59, "59s ago"),
		(60, "1m ago"),
		(3599, "59m ago"),
		(3600, "1h 00m ago"),
		(16_507, "4h 35m ago"),
		(86_399, "23h 59m ago"),
		(86_400, "1d 00h ago"),
		(183_600, "2d 03h ago"),
	];
	for (second, expected) in table {
		assert_eq!(
			plain(age(Duration::from_secs(second))),
			expected,
			"{second}s"
		);
	}
}

#[test]
fn age_second_is_green() {
	assert_eq!(
		colored(40),
		"\x1b[38;2;110;200;100m\x1b[1m40\x1b[0m\x1b[38;2;110;200;100m\x1b[2ms\x1b[0m \x1b[2mago\x1b[0m"
	);
}

#[test]
fn age_minute_is_sea_green() {
	assert_eq!(
		colored(720),
		"\x1b[38;2;70;190;130m\x1b[1m12\x1b[0m\x1b[38;2;70;190;130m\x1b[2mm\x1b[0m \x1b[2mago\x1b[0m"
	);
}

#[test]
fn age_hour_and_its_minute_each_own_a_hue() {
	assert_eq!(
		colored(16_507),
		"\x1b[38;2;50;180;170m\x1b[1m4\x1b[0m\x1b[38;2;50;180;170m\x1b[2mh\x1b[0m \x1b[38;2;70;190;130m\x1b[1m35\x1b[0m\x1b[38;2;70;190;130m\x1b[2mm\x1b[0m \x1b[2mago\x1b[0m"
	);
}

#[test]
fn age_day_and_its_hour_each_own_a_hue() {
	assert_eq!(
		colored(183_600),
		"\x1b[38;2;90;140;230m\x1b[1m2\x1b[0m\x1b[38;2;90;140;230m\x1b[2md\x1b[0m \x1b[38;2;50;180;170m\x1b[1m03\x1b[0m\x1b[38;2;50;180;170m\x1b[2mh\x1b[0m \x1b[2mago\x1b[0m"
	);
}

#[test]
fn age_markup_is_its_own_leaf() {
	assert_eq!(
		markup(age(Duration::from_secs(16_507))),
		"{age}4h 35m ago{/}"
	);
}

#[test]
fn age_survives_json_roundtrip_as_whole_second() {
	let encoded = age(Duration::from_millis(16_507_900));
	assert_eq!(encoded.value(), &json!(16_507_u64));
	assert_eq!(
		serde_json::from_value::<AgeSecond>(encoded.value().clone()).unwrap(),
		AgeSecond(16_507)
	);
}
