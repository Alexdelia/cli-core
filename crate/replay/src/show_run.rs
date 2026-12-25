use std::convert::identity;

use app::{Context, Environment, Exit, RunSettingSource};
use signal::{SignalWatch, SignalWatchSetup};
#[cfg(feature = "report")]
use ui::ReportConfig;
use ui::run_dir::is_live;
use ui::{Mode, OutputOption, Stdio, Terminal, Theme, mode, recorded_size};

use crate::follow_run::follow_run;
use crate::render_exit::render_exit;
use crate::render_view::render_view;
use crate::run_pick::picked_run;
#[cfg(feature = "report")]
use crate::view_config::{past_run_config, view_config};
use crate::{ResolvedRun, RunSelector, View, list_run, resolved_run};

struct ShowRequest<'request> {
	env: &'request Environment,
	error_mode: Mode,
	option: OutputOption,
	#[cfg(feature = "report")]
	report: ReportConfig,
	run_setting: &'request dyn RunSettingSource,
	selector: &'request RunSelector,
	theme: &'static Theme,
	view: View,
}

#[must_use]
pub fn show_run(
	view: View,
	selector: &RunSelector,
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	#[cfg(feature = "report")]
	let exit = show_run_with(view, selector, past_run_config(), option, context);
	#[cfg(not(feature = "report"))]
	let exit = selected(view, selector, option, context);
	exit
}

#[cfg(feature = "report")]
#[must_use]
pub fn show_run_with(
	view: View,
	selector: &RunSelector,
	report: ReportConfig,
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	let config = view_config(view, selector.report, report);
	selected(view, selector, config, option, context)
}

fn selected(
	view: View,
	selector: &RunSelector,
	#[cfg(feature = "report")] report: ReportConfig,
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	if selector.list || (selector.run.is_none() && !context.stdio.can_ask()) {
		return list_run(selector, option, context);
	}
	let setup = SignalWatchSetup::of(&context);
	let env = context.env;
	let stdio = context.stdio;
	let request = ShowRequest {
		env,
		error_mode: mode(&option, stdio.terminal(), &env.ui, context.theme),
		option,
		#[cfg(feature = "report")]
		report,
		run_setting: context.run_setting,
		selector,
		theme: context.theme,
		view,
	};
	setup
		.listening(stdio, request.error_mode, |watched_stdio, watch| {
			shown(&request, watched_stdio, watch)
		})
		.unwrap_or_else(identity)
}

fn shown(request: &ShowRequest<'_>, stdio: &mut Stdio, watch: &SignalWatch<'_>) -> Exit {
	match resolved(request, stdio, watch) {
		Ok(Some(run)) => show(request, &run, stdio, watch),
		Ok(None) => Exit::Ok,
		Err(exit) => exit,
	}
}

fn resolved(
	request: &ShowRequest<'_>,
	stdio: &mut Stdio,
	watch: &SignalWatch<'_>,
) -> Result<Option<ResolvedRun>, Exit> {
	let any_scope = request.selector.any_scope;
	match request.selector.run.as_ref() {
		None => picked_run(
			stdio,
			request.error_mode,
			request.env,
			request.run_setting,
			any_scope,
			watch,
		),
		Some(choice) => resolved_run(
			stdio,
			request.error_mode,
			request.env,
			request.run_setting,
			choice,
			any_scope,
		)
		.map(Some),
	}
}

fn show(
	request: &ShowRequest<'_>,
	run: &ResolvedRun,
	stdio: &mut Stdio,
	watch: &SignalWatch<'_>,
) -> Exit {
	let recorded = Terminal {
		size: recorded_size(&run.dir),
		..*stdio.terminal()
	};
	let recorded_mode = mode(&request.option, &recorded, &request.env.ui, request.theme);
	match request.view {
		View::Report if matches!(is_live(&run.dir), Ok(true)) => follow_run(
			&run.dir,
			request.selector,
			#[cfg(feature = "report")]
			request.report,
			recorded_mode,
			request.error_mode,
			stdio,
			watch,
		),
		View::Replay | View::Report => {
			let mut rendered = Ok(());
			let received = watch.watched(stdio, &mut |render_stdio, interrupted| {
				rendered = render_view(
					request.view,
					request.selector,
					#[cfg(feature = "report")]
					request.report,
					&run.dir,
					render_stdio,
					recorded_mode,
					interrupted,
				);
			});
			received.map_or_else(
				|| render_exit(rendered, stdio, request.error_mode),
				|interrupt| Exit::signaled(interrupt.number()),
			)
		}
	}
}
