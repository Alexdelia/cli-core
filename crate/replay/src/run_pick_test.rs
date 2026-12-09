use std::fs;
use std::os::unix::fs::symlink;
use std::time::Duration;

use app::test_support::sandbox::Sandbox;
use app::{Context, Exit, RunSetting};
use proc::Interrupt;
use proc::test_support::refused_interrupt::RefusedInterrupt;
use ui::test_support::asked_list::AskedList;
use ui::test_support::captured::{Captured, captured, failing};
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::{Notice, label, prose};

use crate::test_support::delivered_once::DeliveredOnce;
use crate::test_support::recorded_run::{FINISHED, UNFINISHED, recorded};
use crate::test_support::scoped_app::{SECOND, scoped};
use crate::test_support::shown::{run_with, shown_in};

const OLD: &str = "2026-10-23T15:30:01+02:00_hello_1";
const NEW: &str = "2026-10-23T15:30:03+02:00_exec_1";
const OTHER_SCOPE: &str = "2026-10-23T15:30:05+02:00_build_1";
const FINISHED_REPORT: &str = "OK 1|0/1 250ms\n";

fn prompted(answer_list: Vec<ScriptedAnswer>) -> (Captured, AskedList) {
	let terminal = captured(Some((10, 60)));
	let prompter = ScriptedPrompter::new(answer_list);
	let asked = prompter.asked();
	let prompting = Captured {
		stdio: terminal.stdio.with_prompter(Box::new(prompter)),
		..terminal
	};
	(prompting, asked)
}

fn on_terminal(answer_list: Vec<ScriptedAnswer>) -> Captured {
	prompted(answer_list).0
}

fn picking(picked: Option<usize>) -> Captured {
	on_terminal(vec![ScriptedAnswer::Pick(picked)])
}

fn colorless(mut sandbox: Sandbox) -> Sandbox {
	sandbox.env.ui.color.no_color = true;
	sandbox
}

fn with_run_pair(uncolored: Sandbox) -> Sandbox {
	let sandbox = colorless(uncolored);
	recorded(&sandbox, OLD, label!("hello"), None, FINISHED).unwrap();
	recorded(&sandbox, NEW, label!("exec"), None, UNFINISHED).unwrap();
	sandbox
}

fn sandbox_with_run_pair() -> Sandbox {
	with_run_pair(Sandbox::new().unwrap())
}

fn picked(picked: Option<usize>, word_list: &[&str]) -> (Exit, Captured) {
	shown_in(&sandbox_with_run_pair(), picking(picked), word_list)
}

fn offered(sandbox: &Sandbox, word_list: &[&str]) -> Vec<String> {
	let (captured, asked) = prompted(vec![ScriptedAnswer::Pick(None)]);
	let (exit, _) = shown_in(sandbox, captured, word_list);
	assert_eq!(exit, Exit::Ok, "{word_list:?}");
	let mut asked_list = asked.plain_list();
	assert_eq!(asked_list.len(), 1, "{asked_list:?}");
	asked_list.remove(0)
}

fn report_shown(captured: &Captured) -> bool {
	captured.out.text().unwrap().ends_with(FINISHED_REPORT)
}

fn sandbox_with_run_triple() -> Sandbox {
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

fn run_name_list(sandbox: &Sandbox) -> Vec<String> {
	let mut name_list: Vec<String> = fs::read_dir(sandbox.log_root())
		.unwrap()
		.map(|entry| entry.unwrap().file_name().into_string().unwrap())
		.collect();
	name_list.sort();
	name_list
}

#[test]
fn no_argument_on_a_terminal_picks_the_newest_run() {
	let sandbox = colorless(Sandbox::new().unwrap());
	recorded(&sandbox, OLD, label!("hello"), None, UNFINISHED).unwrap();
	recorded(&sandbox, NEW, label!("exec"), None, FINISHED).unwrap();
	for view in ["report", "replay"] {
		let (exit, captured) = shown_in(&sandbox, picking(Some(0)), &["demo", view]);
		assert_eq!(exit, Exit::Ok, "{view}");
		assert!(report_shown(&captured), "{view}");
	}
}

#[test]
fn second_pick_is_the_older_run() {
	for view in ["report", "replay"] {
		let (exit, captured) = picked(Some(1), &["demo", view]);
		assert_eq!(exit, Exit::Ok, "{view}");
		assert!(report_shown(&captured), "{view}");
	}
}

#[test]
fn picker_offers_each_run_newest_first_named_by_process() {
	for view in ["report", "replay"] {
		let row_list = offered(&sandbox_with_run_pair(), &["demo", view]);
		assert_eq!(row_list.len(), 2, "{row_list:?}");
		assert!(row_list[0].contains(NEW), "{row_list:?}");
		assert!(row_list[0].contains("exec"), "{row_list:?}");
		assert!(row_list[1].contains(OLD), "{row_list:?}");
		assert!(row_list[1].contains("hello"), "{row_list:?}");
	}
}

#[test]
fn other_scope_row_names_its_scope() {
	for view in ["report", "replay"] {
		let row_list = offered(&sandbox_with_run_triple(), &["demo", view, "--any-scope"]);
		assert_eq!(row_list.len(), 3, "{row_list:?}");
		assert!(row_list[0].contains(OTHER_SCOPE), "{row_list:?}");
		assert!(row_list[0].contains("scope"), "{row_list:?}");
		let local_list = offered(&sandbox_with_run_triple(), &["demo", view]);
		assert!(
			local_list.iter().all(|row| !row.contains(OTHER_SCOPE)),
			"{local_list:?}"
		);
	}
}

#[test]
fn cancelling_exits_quietly() {
	let (exit, captured) = picked(None, &["demo", "report"]);
	assert_eq!(exit, Exit::Ok);
	assert!(!report_shown(&captured));
	assert_eq!(captured.err.text().unwrap(), "");
}

#[test]
fn picked_run_records_no_note() {
	for answer in [Some(1), None] {
		let sandbox = sandbox_with_run_pair();
		let before = run_name_list(&sandbox);
		let (exit, captured) = shown_in(&sandbox, picking(answer), &["demo", "report"]);
		assert_eq!(exit, Exit::Ok, "{answer:?}");
		assert_eq!(captured.err.text().unwrap(), "", "{answer:?}");
		assert_eq!(run_name_list(&sandbox), before, "{answer:?}");
	}
}

#[test]
fn other_scope_run_needs_any_scope() {
	for view in ["report", "replay"] {
		let (local_exit, local) = shown_in(
			&sandbox_with_run_triple(),
			picking(Some(0)),
			&["demo", view],
		);
		assert_eq!(local_exit, Exit::Ok, "{view}");
		assert!(!report_shown(&local), "{view}");
		let (exit, captured) = shown_in(
			&sandbox_with_run_triple(),
			picking(Some(0)),
			&["demo", view, "--any-scope"],
		);
		assert_eq!(exit, Exit::Ok, "{view}");
		assert!(report_shown(&captured), "{view}");
	}
}

#[test]
fn no_run_is_an_error_naming_the_scope() {
	for view in ["report", "replay"] {
		let sandbox = colorless(scoped(Sandbox::new().unwrap(), RunSetting::DEFAULT));
		let (exit, captured) = shown_in(&sandbox, on_terminal(Vec::new()), &["demo", view]);
		assert_eq!(exit, Exit::Unavailable, "{view}");
		assert_eq!(
			captured.err.text().unwrap(),
			"error: no matching run outside any workspace\n  help: --any-workspace searches every workspace\n",
			"{view}"
		);
	}
}

fn off_terminal_output(sandbox: &Sandbox, word_list: &[&str]) -> (Exit, String, String) {
	let (exit, captured) = shown_in(sandbox, captured(None), word_list);
	(
		exit,
		captured.out.text().unwrap(),
		captured.err.text().unwrap(),
	)
}

#[test]
fn off_a_terminal_no_argument_is_the_list() {
	for view in ["report", "replay"] {
		for extra in [&[][..], &["--any-scope"][..]] {
			let bare: Vec<&str> = ["demo", view]
				.into_iter()
				.chain(extra.iter().copied())
				.collect();
			let listed: Vec<&str> = bare.iter().copied().chain(["--list"]).collect();
			let (exit, out, err) = off_terminal_output(&sandbox_with_run_triple(), &bare);
			assert_eq!(exit, Exit::Ok, "{bare:?}");
			assert!(out.contains("exec_1"), "{bare:?} {out}");
			assert_eq!(
				(exit, out, err),
				off_terminal_output(&sandbox_with_run_triple(), &listed),
				"{bare:?}"
			);
		}
	}
}

#[test]
fn off_a_terminal_without_any_run_is_the_empty_list() {
	for view in ["report", "replay"] {
		let bare = ["demo", view];
		let listed = ["demo", view, "--list"];
		assert_eq!(
			off_terminal_output(&Sandbox::new().unwrap(), &bare),
			off_terminal_output(&Sandbox::new().unwrap(), &listed),
			"{view}"
		);
	}
}

#[test]
fn explicit_latest_on_a_terminal_never_picks() {
	let sandbox = sandbox_with_run_pair();
	symlink(OLD, sandbox.latest_run()).unwrap();
	let (exit, captured) = shown_in(
		&sandbox,
		on_terminal(Vec::new()),
		&["demo", "report", "latest"],
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(captured.out.text().unwrap(), FINISHED_REPORT);
}

#[test]
fn an_unreadable_log_root_is_io_error() {
	let sandbox = colorless(Sandbox::new().unwrap());
	let log_root = sandbox.log_root();
	fs::create_dir_all(log_root.parent().unwrap()).unwrap();
	fs::write(&log_root, "").unwrap();
	let (exit, captured) = shown_in(&sandbox, picking(Some(0)), &["demo", "report"]);
	assert_eq!(exit, Exit::IoError);
	let stderr = captured.err.text().unwrap();
	assert!(
		stderr.starts_with("error: cannot read runs under "),
		"{stderr}"
	);
}

#[test]
fn a_stopped_picker_is_io_error() {
	let (exit, captured) = shown_in(
		&sandbox_with_run_pair(),
		on_terminal(Vec::new()),
		&["demo", "report"],
	);
	assert_eq!(exit, Exit::IoError);
	let stderr = captured.err.text().unwrap();
	assert!(stderr.contains("the picker stopped: "), "{stderr}");
}

#[test]
fn a_broken_run_setting_warns_and_offers_every_scope() {
	let broken = RunSetting {
		warning: Some(Notice::from(prose!("unknown key run.agee"))),
		..RunSetting::DEFAULT
	};
	let sandbox = sandbox_with_run_triple().with_run_setting(broken);
	let (prompting, asked) = prompted(vec![ScriptedAnswer::Pick(Some(0))]);
	let (exit, captured) = shown_in(&sandbox, prompting, &["demo", "report"]);
	assert_eq!(exit, Exit::Ok);
	assert!(report_shown(&captured));
	assert_eq!(
		captured.err.text().unwrap(),
		"warning: unknown key run.agee\n"
	);
	assert_eq!(asked.plain_list()[0].len(), 3);
}

#[test]
fn unwritable_warning_is_io_error() {
	let broken = RunSetting {
		warning: Some(Notice::from(prose!("unknown key run.agee"))),
		..RunSetting::DEFAULT
	};
	let sandbox = sandbox_with_run_pair().with_run_setting(broken);
	let prompter = ScriptedPrompter::new(vec![ScriptedAnswer::Pick(Some(0))]);
	let mut stdio = failing(None, Some(0)).with_prompter(Box::new(prompter));
	let exit = run_with(sandbox.context(&mut stdio), &["demo", "report"]);
	assert_eq!(exit, Exit::IoError);
}

#[test]
fn interrupted_pick_exits_130_without_error_line() {
	for view in ["report", "replay"] {
		let (exit, captured) = shown_in(
			&sandbox_with_run_pair(),
			on_terminal(vec![ScriptedAnswer::Interrupt]),
			&["demo", view],
		);
		assert_eq!(exit, Exit::Code(130), "{view}");
		assert_eq!(captured.out.text().unwrap(), "", "{view}");
		assert_eq!(captured.err.text().unwrap(), "", "{view}");
	}
}

#[test]
fn sigterm_while_picking_exits_143() {
	let sandbox = sandbox_with_run_pair().interrupted(vec![(Duration::ZERO, Interrupt::Terminate)]);
	let (exit, captured) = shown_in(
		&sandbox,
		on_terminal(vec![ScriptedAnswer::WaitUntilInterrupted]),
		&["demo", "replay"],
	);
	assert_eq!(exit, Exit::Code(143));
	assert_eq!(captured.err.text().unwrap(), "");
}

#[test]
fn picker_without_signal_source_is_os_error() {
	let sandbox = sandbox_with_run_pair();
	let mut captured = picking(Some(0));
	let context = Context {
		signal_source: &RefusedInterrupt,
		..sandbox.context(&mut captured.stdio)
	};
	let exit = run_with(context, &["demo", "replay"]);
	assert_eq!(exit, Exit::OsError);
	let err = captured.err.text().unwrap();
	assert!(err.starts_with("error: cannot listen for signals"), "{err}");
}

#[test]
fn interrupt_after_the_pick_stops_the_render() {
	for view in ["report", "replay"] {
		let sandbox =
			sandbox_with_run_pair().interrupted(vec![(Duration::ZERO, Interrupt::Interrupt)]);
		let (exit, captured) = shown_in(&sandbox, picking(Some(0)), &["demo", view]);
		assert_eq!(exit, Exit::Code(130), "{view}");
		assert_eq!(captured.out.text().unwrap(), "", "{view}");
		assert_eq!(captured.err.text().unwrap(), "", "{view}");
	}
}

#[test]
fn ctrl_c_between_the_pick_and_the_render_is_not_swallowed() {
	for view in ["report", "replay"] {
		let sandbox = sandbox_with_run_pair();
		let source = DeliveredOnce::new(Interrupt::Interrupt);
		let mut captured = picking(Some(0));
		let context = Context {
			signal_source: &source,
			..sandbox.context(&mut captured.stdio)
		};
		let exit = run_with(context, &["demo", view]);
		assert_eq!(exit, Exit::Code(130), "{view}");
		assert_eq!(captured.out.text().unwrap(), "", "{view}");
		assert_eq!(captured.err.text().unwrap(), "", "{view}");
	}
}

#[test]
fn render_without_signal_source_is_os_error() {
	let sandbox = sandbox_with_run_pair();
	let mut captured = on_terminal(Vec::new());
	let context = Context {
		signal_source: &RefusedInterrupt,
		..sandbox.context(&mut captured.stdio)
	};
	let exit = run_with(context, &["demo", "replay", NEW]);
	assert_eq!(exit, Exit::OsError);
	assert_eq!(captured.out.text().unwrap(), "");
	let err = captured.err.text().unwrap();
	assert!(err.starts_with("error: cannot listen for signals"), "{err}");
}
