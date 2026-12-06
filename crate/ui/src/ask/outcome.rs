use std::iter;

use super::AskError;
use crate::fragment::Fragment;
use crate::label;
use crate::resource::{self, word};

pub(crate) fn confirmed_outcome(
	question: &[Fragment],
	answer: &Result<bool, AskError>,
) -> Option<Vec<Fragment>> {
	let answer_word = match *answer {
		Ok(true) => resource::label(label!("yes")),
		Ok(false) => resource::label(label!("no")),
		Err(AskError::Interrupted) => word::cancelled(),
		Err(AskError::Io(_) | AskError::NoTerminal) => return None,
	};
	Some(
		question
			.iter()
			.cloned()
			.chain(iter::once(answer_word))
			.collect(),
	)
}

pub(crate) fn picked_outcome(
	item_list: &[Fragment],
	answer: &Result<Option<usize>, AskError>,
) -> Option<Vec<Fragment>> {
	let picked = match *answer {
		Ok(picked) => picked.and_then(|index| item_list.get(index).cloned()),
		Err(AskError::Interrupted) => None,
		Err(AskError::Io(_) | AskError::NoTerminal) => return None,
	};
	Some(vec![picked.unwrap_or_else(word::cancelled)])
}
