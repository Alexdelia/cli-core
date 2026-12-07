use app::Exit;
use ui::{AskError, Fragment, Mode, Stdio, pick};

use crate::SignalWatch;

pub fn interruptible_pick(
	watch: &SignalWatch<'_>,
	stdio: &mut Stdio,
	mode: Mode,
	item_list: &[Fragment],
) -> Result<Result<Option<usize>, AskError>, Exit> {
	let mut picked = Ok(None);
	let received = watch.watched(stdio, &mut |prompt_stdio, interrupted| {
		picked = pick(prompt_stdio, mode, item_list, interrupted);
	});
	match picked {
		Err(AskError::Interrupted) => Err(Exit::interrupted_ask(received)),
		answer => Ok(answer),
	}
}
