use app::Exit;
use app::test_support::sandbox::Sandbox;
use ui::OutputOption;

use crate::Notification;
use crate::test_support::installed_notify_send::installed_notify_send;
use crate::test_support::marked_theme::MARKED_THEME;
use crate::test_support::notify_call::{
	LAUNCHED, MISSING_PROGRAM, NotifyInput, notify_call, notify_call_of,
};

const OK_SENT: [&str; 5] = [
	"notify-send",
	"--app-name=demo",
	"--",
	"OK",
	"demo-1234 check --full",
];

#[test]
fn passed_command_sends_ok_once_and_prints_nothing() {
	let sandbox = Sandbox::new().unwrap();
	let call = notify_call(&sandbox, Exit::Ok, None, LAUNCHED);
	assert_eq!(call.sent_list, [OK_SENT]);
	assert_eq!((call.out.as_str(), call.err.as_str()), ("", ""));
}

#[test]
fn every_other_exit_sends_a_critical_ko() {
	let sandbox = Sandbox::new().unwrap();
	for exit in [Exit::Code(1), Exit::Unavailable, Exit::Code(143)] {
		let call = notify_call(&sandbox, exit, None, LAUNCHED);
		assert_eq!(
			call.sent_list,
			[[
				"notify-send",
				"--app-name=demo",
				"--urgency=critical",
				"--",
				"KO",
				"demo-1234 check --full"
			]],
			"{exit:?}"
		);
	}
}

#[test]
fn missing_notify_send_is_no_warning() {
	let sandbox = Sandbox::new().unwrap();
	let call = notify_call(&sandbox, Exit::Ok, None, MISSING_PROGRAM);
	assert_eq!(call.sent_list, [OK_SENT]);
	assert_eq!((call.out.as_str(), call.err.as_str()), ("", ""));
}

#[test]
fn installed_notify_send_that_cannot_start_warns_on_stderr() {
	let mut sandbox = Sandbox::new().unwrap();
	installed_notify_send(&mut sandbox);
	let call = notify_call(&sandbox, Exit::Ok, None, MISSING_PROGRAM);
	assert_eq!(call.sent_list, [OK_SENT]);
	assert_eq!(call.out, "");
	assert_eq!(
		call.err,
		"warning: cannot notify: No such file or directory (os error 2)\n"
	);
}

#[test]
fn app_name_comes_from_the_environment() {
	let mut sandbox = Sandbox::new().unwrap();
	sandbox.env.app.name = "other";
	let call = notify_call(&sandbox, Exit::Ok, None, LAUNCHED);
	assert_eq!(
		call.sent_list,
		[[
			"notify-send",
			"--app-name=other",
			"--",
			"OK",
			"demo-1234 check --full"
		]]
	);
}

#[test]
fn title_comes_from_the_context_theme() {
	let sandbox = Sandbox::new().unwrap();
	let call = notify_call_of(
		&sandbox,
		&NotifyInput {
			theme: &MARKED_THEME,
			..NotifyInput::default()
		},
	);
	assert_eq!(
		call.sent_list,
		[[
			"notify-send",
			"--app-name=demo",
			"--",
			"&lt;OK&gt; &amp; done",
			"demo-1234 check --full"
		]]
	);
}

#[test]
fn warning_follows_the_output_option() {
	let mut sandbox = Sandbox::new().unwrap();
	installed_notify_send(&mut sandbox);
	let call = notify_call_of(
		&sandbox,
		&NotifyInput {
			failure: MISSING_PROGRAM,
			option: OutputOption {
				markup: true,
				..OutputOption::default()
			},
			..NotifyInput::default()
		},
	);
	assert!(
		call.err.starts_with("{keyword}warning{/}: cannot notify: "),
		"{err}",
		err = call.err
	);
}

#[test]
fn long_text_is_cut_on_a_character_before_it_is_escaped() {
	let sandbox = Sandbox::new().unwrap();
	let command = "\u{e9}&".repeat(20_000);
	let target = "\u{4e2d}".repeat(20_000);
	let call = notify_call_of(
		&sandbox,
		&NotifyInput {
			notification: Notification {
				command: &command,
				target: Some(&target),
			},
			..NotifyInput::default()
		},
	);
	let body = format!(
		"{target} {command}",
		target = "\u{4e2d}".repeat(500),
		command = "\u{e9}&amp;".repeat(250)
	);
	assert_eq!(
		call.sent_list,
		[["notify-send", "--app-name=demo", "--", "OK", body.as_str()]]
	);
}
