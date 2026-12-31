use ui::TerminalSize;

use super::passthrough_terminal::{PassthroughTerminal, TerminalEvent};
use super::session_handle::Session;
use crate::runner::Child;
use crate::signal_source::Interrupt;

pub(super) fn pressed(
	session: &Session<'_>,
	terminal: &mut PassthroughTerminal<'_>,
	event: TerminalEvent,
) {
	match event {
		TerminalEvent::InputEnd => terminal.stop(),
		TerminalEvent::Key(key) => {
			if terminal.forward(&key, session.clock()) {
				session.token_tree().interrupt(Interrupt::Interrupt);
			}
		}
		TerminalEvent::StillAlive => session.token_tree().interrupt(Interrupt::Interrupt),
	}
}

pub(super) fn resize(child: &mut dyn Child, size: Option<TerminalSize>) {
	if let Some(resized) = size
		&& let Err(error) = child.resize(resized)
	{
		tracing::debug!("cannot resize the terminal: {error}");
	}
}
