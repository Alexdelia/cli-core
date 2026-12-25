use std::io;
use std::path::Path;

use app::{Context, Exit};
use jiff::Timestamp;
use proc::SpawnError;
use ui::resource::{Outcome, io_error, notified};
use ui::{Event, Notice, OutputOption, Prose, mode, prose, record_appended, report_warning};

use crate::Notification;
use crate::notify_program::notify_program;

pub fn notify(
	context: &mut Context<'_>,
	option: OutputOption,
	notification: &Notification<'_>,
	exit: Exit,
	run_dir: Option<&Path>,
	ended: Timestamp,
) {
	let event = sent(context, option, &notification.shortened(), verdict_of(exit));
	let appended = run_dir.map_or(Ok(()), |run| record_appended(run, ended, event));
	if let Err(error) = appended {
		warned(context, option, &Notice::from(not_recorded(&error)));
	}
}

fn sent(
	context: &mut Context<'_>,
	option: OutputOption,
	notification: &Notification<'_>,
	verdict: Outcome,
) -> Event {
	let program = notify_program(context.env.app.name, context.theme, verdict, notification);
	match (context.detach)(&program) {
		Ok(_launched) => Event::Info(vec![notified(
			verdict,
			notification.target,
			notification.command,
		)]),
		Err(error) => {
			let notice = Notice::from(not_notified(&error));
			warned(context, option, &notice);
			Event::Warn(notice)
		}
	}
}

fn verdict_of(exit: Exit) -> Outcome {
	if exit == Exit::Ok {
		Outcome::Ok
	} else {
		Outcome::Ko
	}
}

fn warned(context: &mut Context<'_>, option: OutputOption, notice: &Notice) {
	let mode = mode(
		&option,
		context.stdio.terminal(),
		&context.env.ui,
		context.theme,
	);
	drop(report_warning(context.stdio, mode, notice));
}

fn not_notified(error: &SpawnError) -> Prose {
	prose!("cannot notify: {}", io_error(&error.source))
}

fn not_recorded(error: &io::Error) -> Prose {
	prose!("cannot record the notification: {}", io_error(error))
}
