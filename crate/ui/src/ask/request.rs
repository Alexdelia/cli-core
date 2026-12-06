use super::AskError;
use crate::console::{Mode, Stdio};
use crate::fragment::Fragment;

pub fn pick(
	stdio: &mut Stdio,
	mode: Mode,
	item_list: &[Fragment],
	interrupted: &dyn Fn() -> bool,
) -> Result<Option<usize>, AskError> {
	stdio.prompter()?.pick(item_list, mode, interrupted)
}
