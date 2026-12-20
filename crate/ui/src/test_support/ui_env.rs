use crate::console::{LiveChoice, OutputOption, Terminal, UiEnv};
use crate::event::TerminalSize;
use clap::ColorChoice;

pub(crate) const TERMINAL: Terminal = Terminal {
	is_terminal: true,
	size: Some(TerminalSize { cols: 80, rows: 24 }),
	stderr_is_terminal: true,
};

pub(crate) const SIZELESS_TERMINAL: Terminal = Terminal {
	is_terminal: true,
	size: None,
	stderr_is_terminal: true,
};

pub(crate) const PIPE: Terminal = Terminal {
	is_terminal: false,
	size: None,
	stderr_is_terminal: false,
};

pub(crate) fn color(choice: Option<ColorChoice>) -> OutputOption {
	OutputOption {
		color: choice,
		..OutputOption::default()
	}
}

pub(crate) fn live(choice: LiveChoice) -> OutputOption {
	OutputOption {
		live: Some(choice),
		..OutputOption::default()
	}
}

pub(crate) fn plain_env() -> UiEnv {
	UiEnv::default()
}

pub(crate) fn claude_code() -> UiEnv {
	UiEnv {
		claude_code: true,
		..UiEnv::default()
	}
}

pub(crate) fn term(value: &str) -> UiEnv {
	UiEnv {
		term: Some(value.to_owned()),
		..UiEnv::default()
	}
}
