use std::io;

use super::drawing_prompter::DrawingPrompter;
use super::failing_writer::FailingWriter;
use super::preset_mode::PLAIN;
use super::scripted_prompter::ScriptedAnswer;
use super::shared_buffer::SharedBuffer;
use crate::ask::{AskError, Prompter as _};
use crate::{label, resource};

#[test]
fn confirm_draws_the_question_then_erases_it() {
	let out = SharedBuffer::default();
	let mut prompter =
		DrawingPrompter::new(Box::new(out.clone()), vec![ScriptedAnswer::Confirm(true)]);
	let question = [resource::label(label!("clean"))];
	assert!(prompter.confirm(&question, PLAIN, &|| false).unwrap());
	assert_eq!(out.text().unwrap(), "clean [y/N] \r\x1b[2K");
}

#[test]
fn pick_draws_nothing() {
	let out = SharedBuffer::default();
	let mut prompter =
		DrawingPrompter::new(Box::new(out.clone()), vec![ScriptedAnswer::Pick(Some(0))]);
	assert_eq!(prompter.pick(&[], PLAIN, &|| false).unwrap(), Some(0));
	assert_eq!(out.text().unwrap(), "");
}

#[test]
fn unwritable_output_is_io() {
	let mut prompter = DrawingPrompter::new(
		Box::new(FailingWriter::after(0)),
		vec![ScriptedAnswer::Confirm(true)],
	);
	let answer = prompter.confirm(&[], PLAIN, &|| false);
	assert!(
		matches!(&answer, Err(AskError::Io(error)) if error.kind() == io::ErrorKind::StorageFull),
		"{answer:?}"
	);
}

#[test]
fn unwritable_erase_is_io() {
	let mut prompter = DrawingPrompter::new(
		Box::new(FailingWriter::after(1)),
		vec![ScriptedAnswer::Confirm(true)],
	);
	let answer = prompter.confirm(&[], PLAIN, &|| false);
	assert!(
		matches!(&answer, Err(AskError::Io(error)) if error.kind() == io::ErrorKind::StorageFull),
		"{answer:?}"
	);
}
