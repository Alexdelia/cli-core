use std::io;

use ui::{OutputOption, Stdio, Theme, mode, prose, resource};

use crate::fail::fail;
use crate::{Environment, Exit};

pub fn fail_without_cwd(
	stdio: &mut Stdio,
	env: &Environment,
	option: OutputOption,
	theme: &'static Theme,
	error: &io::Error,
) -> Exit {
	let mode = mode(&option, stdio.terminal(), &env.ui, theme);
	let prose = prose!(
		"cannot read the current directory: {}",
		resource::io_error(error)
	);
	fail(stdio, mode, &prose, Exit::OsError)
}
