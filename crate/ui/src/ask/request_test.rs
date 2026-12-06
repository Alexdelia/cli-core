use std::io;

use super::{AskError, confirm, pick};
use crate::console::{Stdio, Terminal};
use crate::event::Stream;
use crate::test_support::captured::{Captured, captured};
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use crate::{Fragment, label, resource};

fn question() -> Vec<Fragment> {
	vec![resource::label(label!("clean")), resource::size(1536)]
}

fn answering(answer_list: Vec<ScriptedAnswer>) -> Captured {
	let captured = captured(None);
	Captured {
		stdio: captured
			.stdio
			.with_prompter(Box::new(ScriptedPrompter::new(answer_list))),
		..captured
	}
}

#[test]
fn pick_returns_the_prompter_answer() {
	let mut captured = answering(vec![ScriptedAnswer::Pick(Some(1))]);
	let picked = pick(&mut captured.stdio, PLAIN, &question(), &|| false);
	assert_eq!(picked.unwrap(), Some(1));
}

#[test]
fn pick_without_prompter_is_no_terminal() {
	let mut captured = captured(None);
	let answer = pick(&mut captured.stdio, PLAIN, &question(), &|| false);
	assert_eq!(format!("{answer:?}"), "Err(NoTerminal)");
	assert_eq!(captured.out.text().unwrap(), "");
	assert_eq!(captured.err.text().unwrap(), "");
}

#[test]
fn pick_after_unwritable_output_is_io() {
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(io::sink()),
		Terminal::default(),
	)
	.with_prompter(Box::new(ScriptedPrompter::new(vec![ScriptedAnswer::Pick(
		Some(0),
	)])));
	stdio.write_unflushed(Stream::Stdout, "pending");
	let answer = pick(&mut stdio, PLAIN, &question(), &|| false);
	assert!(
		matches!(&answer, Err(AskError::Io(error)) if error.kind() == io::ErrorKind::StorageFull),
		"{answer:?}"
	);
}

#[test]
fn confirm_returns_the_prompter_answer() {
	let mut captured = answering(vec![
		ScriptedAnswer::Confirm(true),
		ScriptedAnswer::Confirm(false),
	]);
	assert!(confirm(&mut captured.stdio, PLAIN, &question(), &|| false).unwrap());
	assert!(!confirm(&mut captured.stdio, PLAIN, &question(), &|| false).unwrap());
}

#[test]
fn confirm_interrupted_is_interrupted() {
	let mut captured = answering(vec![ScriptedAnswer::WaitUntilInterrupted]);
	let answer = confirm(&mut captured.stdio, PLAIN, &question(), &|| true);
	assert_eq!(format!("{answer:?}"), "Err(Interrupted)");
}

#[test]
fn confirm_without_prompter_is_no_terminal() {
	let mut captured = captured(None);
	let answer = confirm(&mut captured.stdio, PLAIN, &question(), &|| false);
	assert_eq!(format!("{answer:?}"), "Err(NoTerminal)");
	assert_eq!(captured.out.text().unwrap(), "");
	assert_eq!(captured.err.text().unwrap(), "");
}

#[test]
fn confirm_at_end_of_input_is_io() {
	let mut captured = answering(Vec::new());
	let answer = confirm(&mut captured.stdio, PLAIN, &question(), &|| false);
	assert!(
		matches!(&answer, Err(AskError::Io(error)) if error.kind() == io::ErrorKind::UnexpectedEof),
		"{answer:?}"
	);
}

#[test]
fn confirm_after_unwritable_output_is_io() {
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(io::sink()),
		Terminal::default(),
	)
	.with_prompter(Box::new(ScriptedPrompter::new(vec![
		ScriptedAnswer::Confirm(true),
	])));
	stdio.write_unflushed(Stream::Stdout, "pending");
	let answer = confirm(&mut stdio, PLAIN, &question(), &|| false);
	assert!(
		matches!(&answer, Err(AskError::Io(error)) if error.kind() == io::ErrorKind::StorageFull),
		"{answer:?}"
	);
}
