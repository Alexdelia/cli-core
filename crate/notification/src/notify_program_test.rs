use ui::THEME;
use ui::resource::Outcome;

use super::notify_program::notify_program;
use crate::Notification;
use crate::test_support::argument_list::argument_list;
use crate::test_support::marked_theme::MARKED_THEME;
use crate::test_support::notify_call::CHECK;

fn sent(verdict: Outcome, notification: &Notification<'_>) -> Vec<String> {
	argument_list(&notify_program("demo", &THEME, verdict, notification))
}

#[test]
fn passed_command_is_sent_without_urgency() {
	assert_eq!(
		sent(Outcome::Ok, &CHECK),
		[
			"notify-send",
			"--app-name=demo",
			"--",
			"OK",
			"demo-1234 check --full"
		]
	);
}

#[test]
fn failed_command_is_sent_as_critical() {
	assert_eq!(
		sent(Outcome::Ko, &CHECK),
		[
			"notify-send",
			"--app-name=demo",
			"--urgency=critical",
			"--",
			"KO",
			"demo-1234 check --full"
		]
	);
}

#[test]
fn command_without_a_target_is_sent_alone() {
	let notification = Notification {
		target: None,
		..CHECK
	};
	assert_eq!(
		sent(Outcome::Ok, &notification),
		["notify-send", "--app-name=demo", "--", "OK", "check --full"]
	);
}

#[test]
fn body_markup_is_escaped_once() {
	let notification = Notification {
		command: "check 'a && b > c'",
		target: Some("<b>&lt;"),
	};
	assert_eq!(
		sent(Outcome::Ok, &notification).last().map(String::as_str),
		Some("&lt;b&gt;&amp;lt; check 'a &amp;&amp; b &gt; c'")
	);
}

#[test]
fn title_markup_is_escaped_once() {
	let program = notify_program("demo", &MARKED_THEME, Outcome::Ok, &CHECK);
	assert_eq!(
		argument_list(&program),
		[
			"notify-send",
			"--app-name=demo",
			"--",
			"&lt;OK&gt; &amp; done",
			"demo-1234 check --full"
		]
	);
}

#[test]
fn body_backslash_is_doubled_against_the_expansion_of_notify_send() {
	let notification = Notification {
		command: r"rg '\bfoo\.rs\n'",
		target: Some(r"a\b"),
	};
	assert_eq!(
		sent(Outcome::Ok, &notification).last().map(String::as_str),
		Some(r"a\\b rg '\\bfoo\\.rs\\n'")
	);
}

#[test]
fn command_like_an_option_follows_the_option_terminator() {
	let notification = Notification {
		command: "--full",
		target: None,
	};
	assert_eq!(
		sent(Outcome::Ok, &notification),
		["notify-send", "--app-name=demo", "--", "OK", "--full"]
	);
}
