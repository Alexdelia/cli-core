use proc::Program;
use ui::resource::Outcome;
use ui::{Fragment, Piece, Plain, Serializer as _, StyledLine, Theme, Tone};

use crate::Notification;

const CRITICAL: &str = "--urgency=critical";
pub(crate) const NOTIFY_SEND: &str = "notify-send";
const OPTION_END: &str = "--";
const ROOT: &str = "/";

pub(crate) fn notify_program(
	app_name: &str,
	theme: &'static Theme,
	verdict: Outcome,
	notification: &Notification<'_>,
) -> Program {
	let urgency = (verdict == Outcome::Ko).then_some(CRITICAL);
	Program::new(NOTIFY_SEND, ROOT)
		.arg(format!("--app-name={app_name}"))
		.arg_list(urgency)
		.arg(OPTION_END)
		.arg(markup_escaped(&title(theme, verdict)))
		.arg(backslash_escaped(&markup_escaped(&body(notification))))
}

fn backslash_escaped(text: &str) -> String {
	text.replace('\\', r"\\")
}

fn body(notification: &Notification<'_>) -> String {
	notification.target.map_or_else(
		|| notification.command.to_owned(),
		|target| format!("{target} {command}", command = notification.command),
	)
}

fn markup_escaped(text: &str) -> String {
	text.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
}

fn title(theme: &'static Theme, verdict: Outcome) -> String {
	Plain::new(theme).line(&StyledLine {
		piece_list: vec![Piece::Fragment(Fragment::from(verdict))],
		tone: Tone::Normal,
	})
}
