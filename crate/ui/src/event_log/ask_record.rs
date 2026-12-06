use super::log_error::LogError;
use super::recorder::Recorder;
use crate::ask::{self, AskError, confirmed_outcome, picked_outcome};
use crate::console::Mode;
use crate::event::Event;
use crate::fragment::Fragment;

pub(super) fn ask_confirm(
	recorder: &mut Recorder<'_>,
	mode: Mode,
	question: &[Fragment],
	interrupted: &dyn Fn() -> bool,
) -> Result<Result<bool, AskError>, LogError> {
	if !ready_to_ask(recorder)? {
		return Ok(Err(AskError::NoTerminal));
	}
	let answer = ask::confirm(recorder.stdio(), mode, question, interrupted);
	record_outcome(recorder, confirmed_outcome(question, &answer)).map(|()| answer)
}

pub(super) fn ask_pick(
	recorder: &mut Recorder<'_>,
	mode: Mode,
	item_list: &[Fragment],
	interrupted: &dyn Fn() -> bool,
) -> Result<Result<Option<usize>, AskError>, LogError> {
	if !ready_to_ask(recorder)? {
		return Ok(Err(AskError::NoTerminal));
	}
	let answer = ask::pick(recorder.stdio(), mode, item_list, interrupted);
	record_outcome(recorder, picked_outcome(item_list, &answer)).map(|()| answer)
}

fn ready_to_ask(recorder: &mut Recorder<'_>) -> Result<bool, LogError> {
	if !recorder.stdio().can_ask() {
		return Ok(false);
	}
	recorder.hand_over()?;
	Ok(true)
}

fn record_outcome(
	recorder: &mut Recorder<'_>,
	outcome: Option<Vec<Fragment>>,
) -> Result<(), LogError> {
	outcome.map_or(Ok(()), |fragment_list| {
		recorder.emit(None, Event::Info(fragment_list))
	})
}
