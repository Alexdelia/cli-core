use jiff::civil::date;
use jiff::tz::{self, TimeZone};

use super::run_id::RunId;
use super::run_id_error::RunIdError;
use crate::label;
use crate::test_support::zone::zoned;

fn doctor() -> RunId {
	RunId::new(zoned(12), label!("doctor"), 4242)
}

#[test]
fn run_id_format() {
	assert_eq!(
		doctor().to_string(),
		"2026-10-23T15:30:12+02:00_doctor_4242"
	);
}

#[test]
fn run_id_offset_form() {
	for (offset, text) in [
		(-5, "2026-10-23T15:30:12-05:00_doctor_4242"),
		(0, "2026-10-23T15:30:12+00:00_doctor_4242"),
	] {
		let at = date(2026, 10, 23)
			.at(15, 30, 12, 0)
			.to_zoned_datetime(TimeZone::fixed(tz::offset(offset)))
			.unwrap();
		let id = RunId::new(at, label!("doctor"), 4242);
		assert_eq!(id.to_string(), text);
		assert_eq!(text.parse::<RunId>().unwrap(), id);
	}
}

#[test]
fn run_id_roundtrip() {
	let text = "2026-10-23T15:30:12+02:00_doctor_4242";
	let parsed = text.parse::<RunId>().unwrap();
	assert_eq!(parsed, doctor());
	assert_eq!(parsed.to_string(), text);
}

#[test]
fn run_id_same_instant_other_offset_is_different() {
	let other = RunId::new(
		zoned(12).with_time_zone(TimeZone::fixed(tz::offset(0))),
		label!("doctor"),
		4242,
	);
	assert_ne!(other, doctor());
}

#[test]
fn run_id_suffix_form() {
	let mut id = doctor();
	id.bump();
	assert_eq!(id.to_string(), "2026-10-23T15:30:12+02:00_doctor_4242-2");
	assert_eq!(id.to_string().parse::<RunId>().unwrap(), id);
	assert_eq!(
		id.to_string().parse::<RunId>().unwrap().to_string(),
		id.to_string()
	);
}

#[test]
fn run_id_process_is_its_label() {
	assert_eq!(doctor().process(), &label!("doctor"));
}

#[test]
fn run_id_process_may_contain_separator() {
	let id = RunId::new(zoned(12), label!("test-pre_flight"), 1);
	assert_eq!(id.to_string().parse::<RunId>().unwrap(), id);
}

#[test]
fn run_id_sorts_by_time_then_process() {
	let mut id_list = [
		RunId::new(zoned(13), label!("a"), 1),
		RunId::new(zoned(12), label!("test-preflight"), 1),
		RunId::new(zoned(12), label!("doctor"), 9),
	];
	id_list.sort_by_key(|id| (id.timestamp(), id.process().as_str().to_owned()));
	let by_time: Vec<String> = id_list.iter().map(ToString::to_string).collect();
	let mut lexical = by_time.clone();
	lexical.sort();
	assert_eq!(lexical, by_time);
}

#[test]
fn run_id_rejects_foreign_name() {
	for rejected in [
		"latest",
		"2026-foo",
		"2026-10-23T15:30:12+02:00",
		"2026-10-23T15:30:12+02:00_doctor",
		"2026-10-23T15:30:12+02:00_doctor_x",
		"2026-10-23T15:30:12+02:00_Doctor_1",
		"2026-10-23T15:30:12+02:00_doctor_1-1",
		"2026-10-23T15:30:12+02:00_doctor_04242",
		"2026-10-23T15:30:12+02:00_doctor_+42",
		"2026-10-23T15:30:12+02:00_doctor_1-02",
		"2026-10-23T15:30:12+02:00_doctor_1-x",
		"2026-10-23T15:30:12+02:00xdoctor_1",
		"2026-10-2xT15:30:12+02:00_doctor_1",
		"2026-10-23_15:30:12+02:00_doctor_1",
		"\u{e9}",
	] {
		assert_eq!(
			rejected.parse::<RunId>(),
			Err(RunIdError {
				rejected: rejected.to_owned()
			}),
			"{rejected}"
		);
	}
}

#[test]
fn run_id_error_displays_name() {
	assert_eq!(
		"x".parse::<RunId>().unwrap_err().to_string(),
		r#"invalid run id "x""#
	);
}
