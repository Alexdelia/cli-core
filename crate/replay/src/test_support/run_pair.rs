use crate::test_support::recorded_run::{FINISHED, UNFINISHED, recorded};
use crate::test_support::scoped_app::{SECOND, scoped};
use crate::test_support::shown::shown_in;
use app::test_support::sandbox::Sandbox;
use app::{Exit, RunSetting};
use ui::label;
use ui::test_support::asked_list::AskedList;
use ui::test_support::captured::{Captured, captured};
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};

pub(crate) const OLD: &str = "2026-10-23T15:30:01+02:00_hello_1";

pub(crate) const NEW: &str = "2026-10-23T15:30:03+02:00_exec_1";

pub(crate) const OTHER_SCOPE: &str = "2026-10-23T15:30:05+02:00_build_1";

pub(crate) const FINISHED_REPORT: &str = "OK 1|0/1 250ms\n";

pub(crate) fn prompted(answer_list: Vec<ScriptedAnswer>) -> (Captured, AskedList) {
	let terminal = captured(Some((10, 60)));
	let prompter = ScriptedPrompter::new(answer_list);
	let asked = prompter.asked();
	let prompting = Captured {
		stdio: terminal.stdio.with_prompter(Box::new(prompter)),
		..terminal
	};
	(prompting, asked)
}

pub(crate) fn on_terminal(answer_list: Vec<ScriptedAnswer>) -> Captured {
	prompted(answer_list).0
}

pub(crate) fn picking(picked: Option<usize>) -> Captured {
	on_terminal(vec![ScriptedAnswer::Pick(picked)])
}

pub(crate) fn colorless(mut sandbox: Sandbox) -> Sandbox {
	sandbox.env.ui.color.no_color = true;
	sandbox
}

pub(crate) fn with_run_pair(uncolored: Sandbox) -> Sandbox {
	let sandbox = colorless(uncolored);
	recorded(&sandbox, OLD, label!("hello"), None, FINISHED).unwrap();
	recorded(&sandbox, NEW, label!("exec"), None, UNFINISHED).unwrap();
	sandbox
}

pub(crate) fn sandbox_with_run_pair() -> Sandbox {
	with_run_pair(Sandbox::new().unwrap())
}

pub(crate) fn picked(picked: Option<usize>, word_list: &[&str]) -> (Exit, Captured) {
	shown_in(&sandbox_with_run_pair(), picking(picked), word_list)
}

pub(crate) fn report_shown(captured: &Captured) -> bool {
	captured.out.text().unwrap().ends_with(FINISHED_REPORT)
}

pub(crate) fn sandbox_with_run_triple() -> Sandbox {
	let sandbox = with_run_pair(scoped(Sandbox::new().unwrap(), RunSetting::DEFAULT));
	recorded(
		&sandbox,
		OTHER_SCOPE,
		label!("build"),
		Some(SECOND),
		FINISHED,
	)
	.unwrap();
	sandbox
}
