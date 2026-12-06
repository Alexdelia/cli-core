use crate::event::TerminalSize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Terminal {
	pub is_terminal: bool,
	pub size: Option<TerminalSize>,
	pub stderr_is_terminal: bool,
}
