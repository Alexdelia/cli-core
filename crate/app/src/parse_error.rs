use clap::error::ErrorKind;
use ui::{Stdio, Terminal, UiEnv, color_enabled};

use crate::Exit;

pub(crate) fn parse_error_color(error: &clap::Error, terminal: Terminal, env: &UiEnv) -> bool {
	let is_terminal = if is_informational(error) {
		terminal.is_terminal
	} else {
		terminal.stderr_is_terminal
	};
	color_enabled(None, is_terminal, env)
}

pub(crate) fn write_parse_error(error: &clap::Error, stdio: &mut Stdio, color: bool) -> Exit {
	let rendered = error.render();
	let message = if color {
		rendered.ansi().to_string()
	} else {
		rendered.to_string()
	};
	let mut machine = stdio.machine();
	let (written, exit) = if is_informational(error) {
		(machine.out(&message), Exit::Ok)
	} else {
		(machine.err(&message), Exit::Usage)
	};
	written.map_or(Exit::IoError, |()| exit)
}

fn is_informational(error: &clap::Error) -> bool {
	matches!(
		error.kind(),
		ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
	)
}
