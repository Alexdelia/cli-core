use std::io;

use proc::TerminalInput;
use ui::test_support::captured_polling::captured_polling;
use ui::test_support::preset_mode::{PLAIN, TTY};
use ui::test_support::size_handle::SizeHandle;
use ui::{Mode, Stdio, Terminal, TerminalSize, UiEnv};

pub(super) enum Screen {
	Live(SizeHandle),
	OwnStdio,
	Pipe,
	Terminal(Option<TerminalSize>),
}

pub(super) struct Console {
	pub input: Option<TerminalInput>,
	pub mode: Mode,
	pub on_terminal: bool,
	pub size: Option<TerminalSize>,
	pub stdio: Stdio,
}

pub(super) fn console(screen: Screen) -> Console {
	match screen {
		Screen::Pipe => sink_console(Terminal::default(), false, None),
		Screen::OwnStdio => Console {
			input: None,
			mode: PLAIN,
			on_terminal: false,
			size: None,
			stdio: Stdio::process(&UiEnv::default()),
		},
		Screen::Terminal(size) => sink_console(terminal(size), true, size),
		Screen::Live(size) => {
			let initial = size.get();
			Console {
				input: None,
				mode: TTY,
				on_terminal: true,
				size: initial,
				stdio: captured_polling(terminal(initial), size).stdio,
			}
		}
	}
}

fn sink_console(terminal: Terminal, on_terminal: bool, size: Option<TerminalSize>) -> Console {
	Console {
		input: None,
		mode: PLAIN,
		on_terminal,
		size,
		stdio: Stdio::new(Box::new(io::sink()), Box::new(io::sink()), terminal),
	}
}

pub(super) const fn terminal(size: Option<TerminalSize>) -> Terminal {
	Terminal {
		is_terminal: true,
		stderr_is_terminal: true,
		size,
	}
}
