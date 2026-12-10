use std::ffi::OsString;

use app::{Context, Exit, session_run};
use ui::{OutputOption, label};

use crate::{Probe, render};

#[must_use]
pub fn doctor_command(
	probe_list: &[&dyn Probe],
	argument_list: &[OsString],
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	let env = context.env;
	session_run(
		context,
		label!("doctor"),
		argument_list,
		option,
		async |session| render(probe_list, session, env).await,
	)
}
