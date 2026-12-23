use std::path::PathBuf;

use app::test_support::sandbox::Sandbox;
use app::{Exit, session_run};
use ui::test_support::captured::captured;
use ui::{OutputOption, label};

pub(crate) fn finished_run(sandbox: &Sandbox) -> PathBuf {
	let mut live = captured(None);
	let exit = session_run(
		sandbox.context(&mut live.stdio),
		label!("check"),
		&[],
		OutputOption::default(),
		async |_| Exit::Ok,
	);
	assert_eq!(exit, Exit::Ok);
	sandbox.latest_run()
}
