use crate::test_support::delivered_once::DeliveredOnce;
use crate::test_support::run_pair::{
	NEW, colorless, on_terminal, picking, prompted, report_shown, sandbox_with_run_pair,
	sandbox_with_run_triple,
};
use crate::test_support::shown::{run_with, shown_in};
use app::test_support::sandbox::Sandbox;
use app::{Context, Exit, RunSetting};
use proc::Interrupt;
use proc::test_support::refused_interrupt::RefusedInterrupt;
use std::fs;
use std::time::Duration;
use ui::test_support::captured::failing;
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::{Notice, prose};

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
