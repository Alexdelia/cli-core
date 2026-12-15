use std::ffi::OsString;

use proc::Session;
use ui::{Label, OutputOption, ReportConfig};

use super::session_run::{SessionMode, run_session};
use crate::{Context, Exit, OpenedRun};

pub fn report_session_run<Body>(
	context: Context<'_>,
	process: Label,
	argument_list: &[OsString],
	option: OutputOption,
	config: ReportConfig,
	body: Body,
) -> Exit
where
	Body: AsyncFnOnce(&Session<'_>) -> Exit,
{
	opened_report_session_run(
		context,
		process,
		argument_list,
		option,
		config,
		&|_| {},
		async move |session, _| body(session).await,
	)
}

pub fn opened_report_session_run<Body>(
	context: Context<'_>,
	process: Label,
	argument_list: &[OsString],
	option: OutputOption,
	config: ReportConfig,
	on_opened: &dyn Fn(&OpenedRun),
	body: Body,
) -> Exit
where
	Body: AsyncFnOnce(&Session<'_>, OpenedRun) -> Exit,
{
	run_session(
		context,
		process,
		argument_list,
		option,
		SessionMode::Report(config),
		on_opened,
		body,
	)
}
