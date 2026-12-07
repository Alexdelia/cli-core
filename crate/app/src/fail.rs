use ui::{Mode, Notice, Prose, Stdio, report_error};

use crate::Exit;

pub fn fail(stdio: &mut Stdio, mode: Mode, prose: &Prose, exit: Exit) -> Exit {
	fail_with_help(stdio, mode, &Notice::from(prose.clone()), exit)
}

pub fn fail_with_help(stdio: &mut Stdio, mode: Mode, notice: &Notice, exit: Exit) -> Exit {
	report_error(stdio, mode, notice).map_or(Exit::IoError, |()| exit)
}
