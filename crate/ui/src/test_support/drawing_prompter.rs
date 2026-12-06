use std::io::Write;

use dialoguer::theme::Theme as _;

use super::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use crate::ask::{AskError, PromptTheme, Prompter};
use crate::console::Mode;
use crate::fragment::Fragment;

const ERASE_LINE: &str = "\r\x1b[2K";

pub(crate) struct DrawingPrompter {
	out: Box<dyn Write + Send>,
	scripted: ScriptedPrompter,
}

impl DrawingPrompter {
	pub(crate) fn new(out: Box<dyn Write + Send>, answer_list: Vec<ScriptedAnswer>) -> Self {
		Self {
			out,
			scripted: ScriptedPrompter::new(answer_list),
		}
	}
}

impl Prompter for DrawingPrompter {
	fn confirm(
		&mut self,
		question: &[Fragment],
		mode: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<bool, AskError> {
		let mut drawn = String::new();
		PromptTheme::confirming(mode, question.to_vec(), None)
			.format_confirm_prompt(&mut drawn, "", Some(false))
			.unwrap_or_default();
		self.out.write_all(drawn.as_bytes()).map_err(AskError::Io)?;
		let answer = self.scripted.confirm(question, mode, interrupted);
		self.out
			.write_all(ERASE_LINE.as_bytes())
			.map_err(AskError::Io)?;
		answer
	}

	fn pick(
		&mut self,
		item_list: &[Fragment],
		mode: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<Option<usize>, AskError> {
		self.scripted.pick(item_list, mode, interrupted)
	}
}
