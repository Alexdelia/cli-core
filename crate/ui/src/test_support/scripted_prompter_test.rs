use std::cell::Cell;
use std::io;

use super::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use crate::ask::{AskError, Prompter as _};
use crate::resource::tool::git;
use crate::test_support::preset_mode::PLAIN;
use crate::{Fragment, resource};

fn is_io<T>(answer: &Result<T, AskError>, kind: io::ErrorKind) -> bool {
	matches!(answer, Err(AskError::Io(error)) if error.kind() == kind)
}

#[test]
fn answers_come_in_script_order() {
	let mut prompter = ScriptedPrompter::new(vec![
		ScriptedAnswer::Confirm(true),
		ScriptedAnswer::Pick(Some(1)),
	]);
	assert!(prompter.confirm(&[], PLAIN, &|| false).unwrap());
	assert_eq!(prompter.pick(&[], PLAIN, &|| false).unwrap(), Some(1));
}

#[test]
fn exhausted_script_is_end_of_input() {
	let mut prompter = ScriptedPrompter::new(Vec::new());
	assert!(is_io(
		&prompter.confirm(&[], PLAIN, &|| false),
		io::ErrorKind::UnexpectedEof
	));
}

#[test]
fn interrupt_answers_interrupted() {
	let mut prompter = ScriptedPrompter::new(vec![ScriptedAnswer::Interrupt]);
	let answer = prompter.pick(&[], PLAIN, &|| false);
	assert_eq!(format!("{answer:?}"), "Err(Interrupted)");
}

#[test]
fn wait_polls_until_interrupted() {
	let mut prompter = ScriptedPrompter::new(vec![ScriptedAnswer::WaitUntilInterrupted]);
	let check_count = Cell::new(0_u8);
	let interrupted = || {
		check_count.set(check_count.get() + 1_u8);
		check_count.get() > 2_u8
	};
	let answer = prompter.confirm(&[], PLAIN, &interrupted);
	assert_eq!(format!("{answer:?}"), "Err(Interrupted)");
	assert_eq!(check_count.get(), 3_u8);
}

#[test]
fn answer_of_the_other_kind_is_invalid_input() {
	let mut prompter = ScriptedPrompter::new(vec![
		ScriptedAnswer::Pick(None),
		ScriptedAnswer::Confirm(true),
	]);
	assert!(is_io(
		&prompter.confirm(&[], PLAIN, &|| false),
		io::ErrorKind::InvalidInput
	));
	assert!(is_io(
		&prompter.pick(&[], PLAIN, &|| false),
		io::ErrorKind::InvalidInput
	));
}

#[test]
fn each_question_and_item_list_is_recorded_in_order() {
	let question: Vec<Fragment> = vec![resource::size(1536)];
	let item_list = vec![git::branch("DM-1"), git::branch("develop")];
	let mut prompter = ScriptedPrompter::new(Vec::new());
	let asked = prompter.asked();
	let _unanswered = prompter.confirm(&question, PLAIN, &|| false);
	let _unpicked = prompter.pick(&item_list, PLAIN, &|| false);
	assert_eq!(asked.fragment_list(), [question, item_list]);
	assert_eq!(
		asked.plain_list(),
		[vec!["1.5KiB"], vec!["DM-1", "develop"]]
	);
}
