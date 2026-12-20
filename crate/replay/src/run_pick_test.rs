use crate::test_support::recorded_run::{FINISHED, UNFINISHED, recorded};
use crate::test_support::run_pair::{
	FINISHED_REPORT, NEW, OLD, OTHER_SCOPE, colorless, on_terminal, picking, prompted,
	report_shown, sandbox_with_run_pair, sandbox_with_run_triple,
};
use crate::test_support::scoped_app::scoped;
use crate::test_support::shown::shown_in;
use app::test_support::sandbox::Sandbox;
use app::{Exit, RunSetting};
use std::fs;
use std::os::unix::fs::symlink;
use ui::label;
use ui::test_support::captured::{Captured, captured};
use ui::test_support::scripted_prompter::ScriptedAnswer;

fn offered(sandbox: &Sandbox, word_list: &[&str]) -> Vec<String> {
	let (captured, asked) = prompted(vec![ScriptedAnswer::Pick(None)]);
	let (exit, _) = shown_in(sandbox, captured, word_list);
	assert_eq!(exit, Exit::Ok, "{word_list:?}");
	let mut asked_list = asked.plain_list();
	assert_eq!(asked_list.len(), 1, "{asked_list:?}");
	asked_list.remove(0)
}

fn run_name_list(sandbox: &Sandbox) -> Vec<String> {
	let mut name_list: Vec<String> = fs::read_dir(sandbox.log_root())
		.unwrap()
		.map(|entry| entry.unwrap().file_name().into_string().unwrap())
		.collect();
	name_list.sort();
	name_list
}

fn picked(picked: Option<usize>, word_list: &[&str]) -> (Exit, Captured) {
	shown_in(&sandbox_with_run_pair(), picking(picked), word_list)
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
