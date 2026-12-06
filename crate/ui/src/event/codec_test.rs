use jiff::Timestamp;
use proptest::prelude::*;

use super::codec::encode_line_into;
use super::{ChildLine, Event, Notice, Record, Stream, decode, encode};
use crate::test_support::fixed_seed::fixed_seed;
use crate::test_support::redacted_record::redacted_record;
use crate::test_support::script;
use crate::test_support::strategy::record;
use crate::{Level, label, prose, resource};

proptest! {
	#![proptest_config(fixed_seed())]

	#[test]
	fn record_roundtrip(original in record()) {
		let line = encode(&original);
		prop_assert!(!line.contains('\n'));
		prop_assert_eq!(decode(&line).unwrap(), redacted_record(&original));
	}
}

fn at_epoch(event: Event) -> Record {
	Record {
		at: Timestamp::UNIX_EPOCH,
		event,
		seq: 0,
		task: None,
	}
}

#[test]
fn task_partial_round_trips() {
	let event = Event::TaskPartial {
		line: ChildLine::new("50%"),
		stream: Stream::Stderr,
	};
	let text = r#"{"task_partial":{"line":"50%","stream":"stderr"}}"#;
	assert_eq!(serde_json::to_string(&event).unwrap(), text);
	assert_eq!(serde_json::from_str::<Event>(text).unwrap(), event);
}

#[test]
fn error_record_round_trips_with_help() {
	let event = Event::Error(Notice {
		help: Some(prose!("retry")),
		prose: prose!("boom"),
	});
	let text = r#"{"error":{"help":[{"text":"retry"}],"prose":[{"text":"boom"}]}}"#;
	assert_eq!(serde_json::to_string(&event).unwrap(), text);
	assert_eq!(serde_json::from_str::<Event>(text).unwrap(), event);
}

#[test]
fn warn_record_without_help_omits_it() {
	let event = Event::Warn(Notice::from(prose!("careful")));
	let text = r#"{"warn":{"prose":[{"text":"careful"}]}}"#;
	assert_eq!(serde_json::to_string(&event).unwrap(), text);
	assert_eq!(serde_json::from_str::<Event>(text).unwrap(), event);
}

#[test]
fn notice_of_another_shape_is_refused() {
	drop(serde_json::from_str::<Event>(r#"{"warn":"careful"}"#).unwrap_err());
	drop(serde_json::from_str::<Event>(r#"{"warn":[{"text":"careful"}]}"#).unwrap_err());
}

#[test]
fn debug_record_without_level_is_debug() {
	let text = r#"{"debug":{"message":"spawned","target":"proc"}}"#;
	assert_eq!(
		serde_json::from_str::<Event>(text).unwrap(),
		Event::Debug {
			level: Level::Debug,
			message: "spawned".to_owned(),
			target: "proc".to_owned(),
		}
	);
}

#[test]
fn debug_record_keeps_its_level() {
	let event = Event::Debug {
		level: Level::Trace,
		message: "spawned".to_owned(),
		target: "proc".to_owned(),
	};
	let text = r#"{"debug":{"level":"trace","message":"spawned","target":"proc"}}"#;
	assert_eq!(serde_json::to_string(&event).unwrap(), text);
	assert_eq!(serde_json::from_str::<Event>(text).unwrap(), event);
}

#[test]
fn decode_rejects_garbage_with_message() {
	let error = decode("{").unwrap_err();
	assert!(error.to_string().starts_with("invalid record: "), "{error}");
}

#[test]
fn info_fragment_keeps_path_spans_and_value() {
	let record = at_epoch(Event::Info(vec![resource::label(label!("docker"))]));
	let line = encode(&record);
	assert_eq!(
		line,
		r#"{"at":"1970-01-01T00:00:00Z","event":{"info":[{"flag":"none","path":"label","span_list":[{"text":{"style":"label.name","text":"docker"}}],"value":"docker"}]},"seq":0,"task":null}"#
	);
	assert_eq!(decode(&line).unwrap(), record);
}

#[cfg(feature = "secret")]
#[test]
fn secret_in_a_notice_is_hidden_in_the_record() {
	let record = at_epoch(Event::Warn(Notice::from(prose!(
		"token {}",
		resource::secret("pw-fake")
	))));
	let line = encode(&record);
	assert!(!line.contains("pw-fake"), "{line}");
	assert_eq!(
		line,
		r#"{"at":"1970-01-01T00:00:00Z","event":{"warn":{"prose":[{"text":"token "},{"fragment":{"flag":"secret","path":"secret","span_list":[{"text":{"style":"secret.value","text":"<hidden>"}}],"value":"<hidden>"}}]}},"seq":0,"task":null}"#
	);
	assert_eq!(decode(&line).unwrap(), redacted_record(&record));
	assert_ne!(decode(&line).unwrap(), record);
}

#[test]
fn encode_line_into_appends_one_line() {
	let record = script::info();
	let mut buffer = b"kept".to_vec();
	encode_line_into(&record, &mut buffer);
	assert_eq!(buffer, format!("kept{}\n", encode(&record)).into_bytes());
}
