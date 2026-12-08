use std::time::Duration;

use super::{format_duration, parse_duration};

#[test]
fn parses_each_unit() {
	assert_eq!(parse_duration("2d"), Some(Duration::from_hours(48)));
	assert_eq!(parse_duration("24h"), Some(Duration::from_hours(24)));
	assert_eq!(parse_duration("30m"), Some(Duration::from_mins(30)));
	assert_eq!(parse_duration("45s"), Some(Duration::from_secs(45)));
	assert_eq!(parse_duration("0s"), Some(Duration::ZERO));
}

#[test]
fn rejects_what_is_not_a_count_and_a_unit() {
	for text in [
		"", "d", "7", "7x", "1.5h", "-1h", "+1h", "1h30m", " 1h", "1 h", "1\u{e9}",
	] {
		assert_eq!(parse_duration(text), None, "{text:?}");
	}
}

#[test]
fn rejects_overflow() {
	assert_eq!(parse_duration("18446744073709551615d"), None);
	assert_eq!(parse_duration("99999999999999999999999s"), None);
}

#[test]
fn has_no_cap_of_its_own() {
	assert_eq!(
		parse_duration("3651d"),
		Some(Duration::from_hours(3651 * 24))
	);
}

#[test]
fn formats_with_the_largest_exact_unit() {
	assert_eq!(format_duration(Duration::from_hours(168)), "7d");
	assert_eq!(format_duration(Duration::from_hours(2)), "2h");
	assert_eq!(format_duration(Duration::from_mins(90)), "90m");
	assert_eq!(format_duration(Duration::from_secs(61)), "61s");
	assert_eq!(format_duration(Duration::ZERO), "0s");
}

#[test]
fn format_round_trips_through_parse() {
	for second in [0, 1, 59, 60, 3_600, 86_400, 90_061, 604_800] {
		let duration = Duration::from_secs(second);
		assert_eq!(parse_duration(&format_duration(duration)), Some(duration));
	}
}
