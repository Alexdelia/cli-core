use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use super::render_error::RenderError;
use crate::layout::{self, LineShape};
use crate::test_support::shown::markup_line;

fn event_file() -> PathBuf {
	PathBuf::from("/log/run/events.jsonl")
}

fn schema() -> RenderError {
	RenderError::Schema {
		expected: 3,
		found: 4,
		run: PathBuf::from("/log/run"),
	}
}

fn write(kind: io::ErrorKind) -> RenderError {
	RenderError::Write(Arc::new(io::Error::from(kind)))
}

#[test]
fn only_a_broken_output_pipe_is_quiet() {
	let broken = || Arc::new(io::Error::from(io::ErrorKind::BrokenPipe));
	assert!(RenderError::Write(broken()).is_broken_pipe());
	assert!(!write(io::ErrorKind::StorageFull).is_broken_pipe());
	let unreadable = RenderError::Read {
		event_file: event_file(),
		source: broken(),
	};
	assert!(!unreadable.is_broken_pipe());
}

#[test]
fn render_error_message_names_the_cause() {
	assert_eq!(
		RenderError::Read {
			event_file: event_file(),
			source: Arc::new(io::Error::from(io::ErrorKind::NotFound)),
		}
		.to_string(),
		"cannot read the event log /log/run/events.jsonl: entity not found"
	);
	assert_eq!(
		RenderError::Decode {
			event_file: event_file(),
			line: 3
		}
		.to_string(),
		"invalid record at line 3 of /log/run/events.jsonl"
	);
	assert_eq!(
		schema().to_string(),
		"run /log/run has schema 4, this version reads schema 3"
	);
	assert_eq!(
		write(io::ErrorKind::BrokenPipe).to_string(),
		"cannot write output: broken pipe"
	);
}

#[test]
fn render_error_value_is_a_resource() {
	assert_eq!(
		markup_line(&layout::error(&schema().prose().into(), LineShape::Log)[0]),
		"{keyword}error{/}: run {path.file}/log/run{/} has schema {count}4{/}, this version reads schema {count}3{/}"
	);
}
