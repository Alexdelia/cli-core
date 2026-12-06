use std::io;

use super::AskError;
use super::outcome::confirmed_outcome;
use crate::resource::{self, word};
use crate::{Fragment, label};

fn question() -> Vec<Fragment> {
	vec![resource::label(label!("clean")), resource::size(1536)]
}

fn question_then(word: Fragment) -> Vec<Fragment> {
	let mut outcome = question();
	outcome.push(word);
	outcome
}

fn stopped() -> AskError {
	AskError::Io(io::Error::from(io::ErrorKind::UnexpectedEof))
}

#[test]
fn confirm_outcome_is_the_question_then_the_answer() {
	assert_eq!(
		confirmed_outcome(&question(), &Ok(true)),
		Some(question_then(resource::label(label!("yes"))))
	);
	assert_eq!(
		confirmed_outcome(&question(), &Ok(false)),
		Some(question_then(resource::label(label!("no"))))
	);
	assert_eq!(
		confirmed_outcome(&question(), &Err(AskError::Interrupted)),
		Some(question_then(word::cancelled()))
	);
}

#[test]
fn confirm_without_answer_has_no_outcome() {
	assert_eq!(
		confirmed_outcome(&question(), &Err(AskError::NoTerminal)),
		None
	);
	assert_eq!(confirmed_outcome(&question(), &Err(stopped())), None);
}
