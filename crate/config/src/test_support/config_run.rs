use app::Exit;
use app::test_support::sandbox::Sandbox;
use ui::test_support::captured_on::captured_on;
use ui::{OutputOption, Stdio, Terminal};

use crate::{ConfigCommand, ConfigView, config_command};

pub(crate) fn config_run(
	command: ConfigCommand,
	view: &dyn ConfigView,
	sandbox: &Sandbox,
) -> (Exit, String, String) {
	let mut captured = captured_on(Terminal::default());
	let exit = config_run_on(command, view, sandbox, &mut captured.stdio);
	(
		exit,
		captured.out.text().unwrap(),
		captured.err.text().unwrap(),
	)
}

pub(crate) fn config_run_on(
	command: ConfigCommand,
	view: &dyn ConfigView,
	sandbox: &Sandbox,
	stdio: &mut Stdio,
) -> Exit {
	config_command(
		command,
		view,
		OutputOption::default(),
		sandbox.context(stdio),
	)
}
