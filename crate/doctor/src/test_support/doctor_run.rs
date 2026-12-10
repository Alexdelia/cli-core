use std::ffi::OsString;

use app::test_support::sandbox::Sandbox;
use app::{Context, Exit};
use proc::{Replay, Runner};
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{OutputOption, Stdio, Terminal};

use crate::{Probe, doctor_command};

const MARKUP: OutputOption = OutputOption {
	color: None,
	glyph: None,
	live: None,
	markup: true,
};

pub(crate) fn doctored(probe_list: &[&dyn Probe]) -> (Exit, String) {
	doctored_by(probe_list, &Replay::empty())
}

pub(crate) fn doctored_by(probe_list: &[&dyn Probe], runner: &dyn Runner) -> (Exit, String) {
	let both = SharedBuffer::default();
	let mut stdio = Stdio::new(
		Box::new(both.clone()),
		Box::new(both.clone()),
		Terminal::default(),
	);
	let exit = doctored_on(probe_list, runner, &mut stdio, MARKUP);
	(exit, both.text().unwrap())
}

pub(crate) fn doctored_on(
	probe_list: &[&dyn Probe],
	runner: &dyn Runner,
	stdio: &mut Stdio,
	option: OutputOption,
) -> Exit {
	let sandbox = Sandbox::new().unwrap();
	let context = Context {
		runner,
		..sandbox.context(stdio)
	};
	let argument_list = [OsString::from("demo"), OsString::from("doctor")];
	doctor_command(probe_list, &argument_list, option, context)
}
