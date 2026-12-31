use std::io::sink;
use std::path::Path;
use std::time::Duration;

use app::Exit;
use proc::Replay;
use ui::resource::{self, hinted_command, number, path};
use ui::test_support::failing_writer::FailingWriter;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{OutputOption, Stdio, Terminal, label, prose};

use crate::test_support::doctor_run::{doctored, doctored_on};
use crate::test_support::scripted_probe::ScriptedProbe;
use crate::{Probe, Status, first_failure};

const DAEMON_INFO: &[&str] = &["daemon", "info"];

fn missing_x() -> Status {
	Status::Missing {
		help: prose!("y"),
		prose: prose!("x"),
	}
}

fn passing_probe_list() -> Vec<ScriptedProbe> {
	vec![
		ScriptedProbe::new(label!("git"), Status::Ok),
		ScriptedProbe::new(
			label!("daemon"),
			Status::Skipped(prose!(
				"{} is not a unix socket, not probed",
				resource::env("DAEMON_HOST", "tcp://h:2375")
			)),
		),
		ScriptedProbe::new(
			label!("maintenance"),
			Status::Warned {
				help: prose!("run {}", hinted_command(&["demo", "maintenance"])),
				prose: prose!("{} maintenance todo", number(3)),
			},
		),
	]
}

fn missing_probe_list() -> Vec<ScriptedProbe> {
	vec![
		ScriptedProbe::new(
			label!("flutter"),
			Status::Missing {
				help: prose!("install it as the app documents"),
				prose: prose!("not on PATH"),
			},
		),
		ScriptedProbe::new(
			label!("daemon"),
			Status::Missing {
				help: prose!("start the daemon and add your user to its group"),
				prose: prose!(
					"cannot connect to {}",
					path::file(Path::new("/var/run/daemon.sock"))
				),
			},
		)
		.with_command(DAEMON_INFO),
	]
}

fn copy_probe_list() -> Vec<ScriptedProbe> {
	passing_probe_list()
		.into_iter()
		.chain(missing_probe_list())
		.collect()
}

fn dyn_list(probe_list: &[ScriptedProbe]) -> Vec<&dyn Probe> {
	probe_list
		.iter()
		.map(|probe| -> &dyn Probe { probe })
		.collect()
}

#[test]
fn render_exit_unavailable_when_any_missing() {
	let probe_list = [
		ScriptedProbe::new(label!("git"), Status::Ok),
		ScriptedProbe::new(label!("flutter"), missing_x()),
	];
	assert_eq!(doctored(&dyn_list(&probe_list)).0, Exit::Unavailable);
}

#[test]
fn render_exit_ok_when_all_ok_or_skipped() {
	let probe_list = [
		ScriptedProbe::new(label!("git"), Status::Ok),
		ScriptedProbe::new(label!("daemon"), Status::Skipped(prose!("x"))),
	];
	assert_eq!(doctored(&dyn_list(&probe_list)).0, Exit::Ok);
}

#[test]
fn render_line_matches_copy() {
	let (_, text) = doctored(&dyn_list(&copy_probe_list()));
	insta::with_settings!({ prepend_module_to_snapshot => false }, {
		insta::assert_snapshot!("render_doctor_markup", text);
	});
}

#[test]
fn probe_runs_inside_its_task() {
	let cost = Duration::from_millis(1250);
	let probe_list = [
		ScriptedProbe::new(label!("git"), Status::Ok).with_cost(cost),
		ScriptedProbe::new(label!("daemon"), missing_x())
			.with_command(DAEMON_INFO)
			.with_cost(cost),
	];
	let (_, text) = doctored(&dyn_list(&probe_list));
	assert_eq!(
		text.lines().collect::<Vec<_>>(),
		[
			"{outcome}OK{/} {label}git{/} {duration}1s 250ms{/}",
			"{outcome}KO{/} {command}daemon info{/} {duration}1s 250ms{/}",
			"{keyword}error{/}: x",
			"{keyword}help{/}: y",
			"{outcome}KO{/} {tally}1{/}{separator}|{/}{tally}1{/}{separator}/{/}{tally}2{/} {duration}2s 500ms{/}",
		]
	);
}

#[test]
fn no_probe_is_ok() {
	let (exit, text) = doctored(&[]);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		text,
		"{outcome}OK{/} {tally}0{/}{separator}|{/}{tally}0{/}{separator}/{/}{tally}0{/} {duration}0ms{/}\n"
	);
}

#[test]
fn missing_row_exits_unavailable() {
	let probe_list = [
		ScriptedProbe::new(label!("flutter"), missing_x()),
		ScriptedProbe::new(label!("git"), Status::Ok),
	];
	let (exit, text) = doctored(&dyn_list(&probe_list));
	assert_eq!(exit, Exit::Unavailable);
	assert_eq!(exit.code(), 69_i32);
	assert!(text.contains("{outcome}OK{/} {label}git{/}"), "{text}");
}

#[test]
fn first_failure_keeps_the_first_non_ok_exit() {
	assert_eq!(first_failure([]), Exit::Ok);
	assert_eq!(first_failure([Exit::Ok, Exit::Ok]), Exit::Ok);
	assert_eq!(
		first_failure([Exit::Ok, Exit::IoError, Exit::Unavailable]),
		Exit::IoError
	);
}

fn plain_doctored(stdio: &mut Stdio) -> Exit {
	let probe_list = passing_probe_list();
	doctored_on(
		&dyn_list(&probe_list),
		&Replay::empty(),
		stdio,
		OutputOption::default(),
	)
}

fn plain_write_offset_list() -> Vec<usize> {
	let output = SharedBuffer::default();
	let mut stdio = Stdio::new(
		Box::new(output.clone()),
		Box::new(sink()),
		Terminal::default(),
	);
	assert_eq!(plain_doctored(&mut stdio), Exit::Ok);
	let offset_list = output.write_offset_list();
	assert_ne!(offset_list, Vec::<usize>::new());
	offset_list
}

#[test]
fn output_failure_at_each_stage_is_error() {
	for remaining in plain_write_offset_list() {
		let mut stdio = Stdio::new(
			Box::new(FailingWriter::after_byte(remaining)),
			Box::new(sink()),
			Terminal::default(),
		);
		assert_eq!(
			plain_doctored(&mut stdio),
			Exit::IoError,
			"budget {remaining}"
		);
	}
}

#[test]
fn known_fact_stands_behind_the_name() {
	let probe_list = [ScriptedProbe::new(
		label!("git"),
		Status::Known(prose!("{}", resource::label(label!("2.47.3")))),
	)
	.with_cost(Duration::from_millis(3))];
	let (exit, text) = doctored(&dyn_list(&probe_list));
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		text.lines().next(),
		Some("{outcome}OK{/} {label}git{/} {label}2.47.3{/} {duration}3ms{/}")
	);
}
