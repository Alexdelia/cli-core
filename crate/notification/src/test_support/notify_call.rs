use std::cell::RefCell;
use std::io;
use std::path::Path;

use app::test_support::sandbox::Sandbox;
use app::{Context, Exit};
use jiff::Timestamp;
use proc::{Launched, Program, SpawnError};
use ui::test_support::captured::captured;
use ui::test_support::run_input::at;
use ui::{OutputOption, THEME, Theme};

use super::argument_list::argument_list;
use crate::{Notification, notify};

pub(crate) const NO_SUCH_FILE: i32 = 2;
pub(crate) const LAUNCHED: Option<i32> = None;
pub(crate) const MISSING_PROGRAM: Option<i32> = Some(NO_SUCH_FILE);
pub(crate) const CHECK: Notification<'_> = Notification {
	command: "check --full",
	target: Some("demo-1234"),
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct NotifyInput<'input> {
	pub exit: Exit,
	pub failure: Option<i32>,
	pub notification: Notification<'input>,
	pub option: OutputOption,
	pub run_dir: Option<&'input Path>,
	pub theme: &'static Theme,
}

impl Default for NotifyInput<'_> {
	fn default() -> Self {
		Self {
			exit: Exit::Ok,
			failure: LAUNCHED,
			notification: CHECK,
			option: OutputOption::default(),
			run_dir: None,
			theme: &THEME,
		}
	}
}

#[derive(Debug)]
pub(crate) struct NotifyCall {
	pub err: String,
	pub out: String,
	pub sent_list: Vec<Vec<String>>,
}

pub(crate) fn ended() -> Timestamp {
	at(60_000)
}

fn spawned(failure: Option<i32>) -> Result<Launched, SpawnError> {
	failure.map_or_else(
		|| Ok(Launched::running()),
		|code| Err(SpawnError::from_io(io::Error::from_raw_os_error(code))),
	)
}

pub(crate) fn notify_call(
	sandbox: &Sandbox,
	exit: Exit,
	run_dir: Option<&Path>,
	failure: Option<i32>,
) -> NotifyCall {
	notify_call_of(
		sandbox,
		&NotifyInput {
			exit,
			failure,
			run_dir,
			..NotifyInput::default()
		},
	)
}

pub(crate) fn notify_call_of(sandbox: &Sandbox, input: &NotifyInput<'_>) -> NotifyCall {
	let sent_list = RefCell::new(Vec::new());
	let detach = |program: &Program| {
		sent_list.borrow_mut().push(argument_list(program));
		spawned(input.failure)
	};
	let mut live = captured(None);
	let mut context = Context {
		detach: &detach,
		theme: input.theme,
		..sandbox.context(&mut live.stdio)
	};
	notify(
		&mut context,
		input.option,
		&input.notification,
		input.exit,
		input.run_dir,
		ended(),
	);
	NotifyCall {
		err: live.err.text().unwrap(),
		out: live.out.text().unwrap(),
		sent_list: sent_list.into_inner(),
	}
}
