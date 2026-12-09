use std::ffi::OsString;
use std::time::Duration;

use app::test_support::sandbox::Sandbox;
use app::{Context, Exit, run, unaugmented};
use config::SchemaView;
use config::test_support::demo_schema::DemoSchema;
use config::test_support::located_sandbox::located_sandbox;
use doctor::Executable;
use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;
use ui::test_support::captured_on::captured_on;
use ui::{ChildExit, Stream, Terminal, label, prose};

use crate::Mount;
use crate::test_support::mounting_cli::{HELLO_EXIT, mounted_dispatch};

const SHELL_EXTRA: &str = "demo_extra() {\n\t:\n}\n";
const SHELL_INIT: [&str; 6] = ["demo", "shell", "init", "bash", "--complete-alias", "/x"];

fn run_mounted(
	sandbox: &Sandbox,
	runner: &ScriptedRunner,
	mount: &Mount<'_>,
	word_list: &[&str],
) -> (Exit, String) {
	let mut captured = captured_on(Terminal::default());
	let context = Context {
		runner,
		..sandbox.context(&mut captured.stdio)
	};
	let argument_list: Vec<OsString> = word_list.iter().map(OsString::from).collect();
	let exit = run(
		&argument_list,
		context,
		unaugmented,
		mounted_dispatch(mount),
	);
	(exit, captured.out.text().unwrap())
}

#[test]
fn exec_runs_through_the_core_dispatch() {
	let child = ScriptedChild::default().exit(Duration::ZERO, Some(ChildExit::Code(4)));
	let runner = ScriptedRunner::default().child(&["tool"], child);
	let sandbox = Sandbox::new().unwrap();
	let (exit, out) = run_mounted(
		&sandbox,
		&runner,
		&Mount::DEFAULT,
		&["demo", "exec", "--", "tool"],
	);
	assert_eq!(exit, Exit::Code(4));
	assert!(out.contains("KO tool "), "{out}");
	assert_eq!(runner.spawn_list(), [["tool"]]);
}

#[test]
fn app_command_is_not_taken_by_the_core_dispatch() {
	let runner = ScriptedRunner::default();
	let sandbox = Sandbox::new().unwrap();
	let (exit, out) = run_mounted(&sandbox, &runner, &Mount::DEFAULT, &["demo", "hello"]);
	assert_eq!(exit, HELLO_EXIT);
	assert_eq!(out, "");
	assert_eq!(runner.spawn_list(), Vec::<Vec<String>>::new());
}

#[test]
fn mounted_config_show_runs_through_dispatch() {
	let view = SchemaView::<DemoSchema>::new(());
	let mount = Mount {
		config: &view,
		..Mount::DEFAULT
	};
	let (exit, out) = run_mounted(
		&located_sandbox().unwrap(),
		&ScriptedRunner::default(),
		&mount,
		&["demo", "config", "show"],
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		out,
		"[greeting]\nname = \"world\" # default\n\n[run]\nage = \"1d\" # default\n"
	);
}

#[test]
fn default_mount_shows_no_key() {
	let (exit, out) = run_mounted(
		&located_sandbox().unwrap(),
		&ScriptedRunner::default(),
		&Mount::DEFAULT,
		&["demo", "config", "show"],
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out, "");
}

#[test]
fn mounted_doctor_lists_the_app_probes() {
	let bash = Executable {
		name: label!("bash"),
		help: prose!("install bash"),
	};
	let tool = Executable {
		name: label!("tool"),
		help: prose!("install tool"),
	};
	let mount = Mount {
		probe_list: &[&bash, &tool],
		..Mount::DEFAULT
	};
	let (exit, out) = run_mounted(
		&Sandbox::new().unwrap(),
		&ScriptedRunner::default(),
		&mount,
		&["demo", "doctor"],
	);
	assert_eq!(exit, Exit::Unavailable);
	assert_eq!(out, "KO bash 0ms\nKO tool 0ms\nKO 0|2/2 0ms\n");
}

#[test]
fn default_mount_has_no_probe() {
	let (exit, out) = run_mounted(
		&Sandbox::new().unwrap(),
		&ScriptedRunner::default(),
		&Mount::DEFAULT,
		&["demo", "doctor"],
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out, "OK 0|0/0 0ms\n");
}

#[test]
fn mounted_shell_init_writes_the_extra_snippets() {
	let mount = Mount {
		shell_extra: &[SHELL_EXTRA],
		..Mount::DEFAULT
	};
	let (exit, out) = run_mounted(
		&Sandbox::new().unwrap(),
		&ScriptedRunner::default(),
		&mount,
		&SHELL_INIT,
	);
	assert_eq!(exit, Exit::Ok);
	assert!(out.contains("demo_register_alias_completion() {"), "{out}");
	assert!(out.ends_with(SHELL_EXTRA), "{out}");
}

#[test]
fn default_mount_has_no_extra_snippet() {
	let (exit, out) = run_mounted(
		&Sandbox::new().unwrap(),
		&ScriptedRunner::default(),
		&Mount::DEFAULT,
		&SHELL_INIT,
	);
	assert_eq!(exit, Exit::Ok);
	assert!(out.ends_with("}\n"), "{out}");
	assert!(!out.contains("demo_extra"), "{out}");
}

#[test]
fn mounted_report_renders_the_latest_run() {
	let child = ScriptedChild::default()
		.chunk(Duration::ZERO, Stream::Stdout, &["built"])
		.exit(Duration::ZERO, Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["tool"], child);
	let sandbox = Sandbox::new().unwrap();
	let (exec_exit, live) = run_mounted(
		&sandbox,
		&runner,
		&Mount::DEFAULT,
		&["demo", "exec", "--", "tool"],
	);
	assert_eq!(exec_exit, Exit::Ok);
	for view in ["replay", "report"] {
		let (exit, shown) = run_mounted(
			&sandbox,
			&ScriptedRunner::default(),
			&Mount::DEFAULT,
			&["demo", view, "latest"],
		);
		assert_eq!(exit, Exit::Ok, "{view}");
		assert_eq!(shown, live, "{view}");
	}
	assert_eq!(live, "OK tool 0ms\nOK 1|0/1 0ms\n");
}
