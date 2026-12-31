use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use app::Exit;
use app::test_support::sandbox::Sandbox;
use ui::resource::{Outcome, io_error, notified};
use ui::run_dir::run_outcome;
use ui::test_support::captured::captured;
use ui::test_support::preset_mode::PLAIN;
use ui::test_support::recorded::recorded;
use ui::{Event, Level, Notice, Record, TaskOutcome, prose, render_run};

use crate::Notification;
use crate::test_support::finished_run::finished_run;
use crate::test_support::installed_notify_send::installed_notify_send;
use crate::test_support::notify_call::{
	LAUNCHED, MISSING_PROGRAM, NO_SUCH_FILE, NotifyInput, ended, notify_call, notify_call_of,
};

const NOT_RECORDED: &str =
	"warning: cannot record the notification: Permission denied (os error 13)\n";
const READ_ONLY: u32 = 0o400;

fn replayed(run_dir: &Path) -> (String, String) {
	let mut replay = captured(None);
	render_run(run_dir, &mut replay.stdio, PLAIN, false, &|| false).unwrap();
	(replay.out.text().unwrap(), replay.err.text().unwrap())
}

#[test]
fn sent_notification_is_the_last_event_of_its_run() {
	let sandbox = Sandbox::new().unwrap();
	let run_dir = finished_run(&sandbox);
	let before = recorded(&run_dir).unwrap();
	let call = notify_call(&sandbox, Exit::Ok, Some(&run_dir), LAUNCHED);
	assert_eq!(call.err, "");
	let mut after = recorded(&run_dir).unwrap();
	let last = after.pop().unwrap();
	assert_eq!(after, before);
	assert_eq!(
		last,
		Record {
			at: ended(),
			event: Event::Info(vec![notified(
				Outcome::Ok,
				Some("demo-1234"),
				"check --full"
			)]),
			seq: before.last().unwrap().seq + 1,
			task: None,
		}
	);
}

#[test]
fn replay_shows_the_notification() {
	let sandbox = Sandbox::new().unwrap();
	let run_dir = finished_run(&sandbox);
	let _call = notify_call(&sandbox, Exit::Code(1), Some(&run_dir), LAUNCHED);
	let (out, _err) = replayed(&run_dir);
	assert!(
		out.ends_with("info: notified KO demo-1234 check --full\n"),
		"{out:?}"
	);
}

#[test]
fn notification_keeps_the_recorded_outcome_of_the_run() {
	let sandbox = Sandbox::new().unwrap();
	let run_dir = finished_run(&sandbox);
	let _call = notify_call(&sandbox, Exit::Code(1), Some(&run_dir), MISSING_PROGRAM);
	assert_eq!(run_outcome(&run_dir), Some(TaskOutcome::Passed));
}

#[test]
fn long_notification_keeps_the_recorded_outcome_of_the_run() {
	for character in ["x", "\u{1}", "\u{1f600}"] {
		let sandbox = Sandbox::new().unwrap();
		let run_dir = finished_run(&sandbox);
		let text = character.repeat(20_000);
		let input = NotifyInput {
			notification: Notification {
				command: &text,
				target: Some(&text),
			},
			run_dir: Some(&run_dir),
			..NotifyInput::default()
		};
		assert_eq!(notify_call_of(&sandbox, &input).err, "");
		assert_eq!(
			run_outcome(&run_dir),
			Some(TaskOutcome::Passed),
			"{character:?}"
		);
	}
}

#[test]
fn missing_notify_send_is_recorded_and_replayed_without_a_warning() {
	let sandbox = Sandbox::new().unwrap();
	let run_dir = finished_run(&sandbox);
	let _call = notify_call(&sandbox, Exit::Ok, Some(&run_dir), MISSING_PROGRAM);
	assert_eq!(
		recorded(&run_dir).unwrap().pop().unwrap().event,
		Event::Debug {
			level: Level::Debug,
			message: "not notified: notify-send is not on PATH".to_owned(),
			target: "notification".to_owned(),
		}
	);
	let (_out, err) = replayed(&run_dir);
	assert!(!err.contains("notif"), "{err}");
}

#[test]
fn refused_notify_send_is_recorded_and_replayed_as_a_warning() {
	let mut sandbox = Sandbox::new().unwrap();
	installed_notify_send(&mut sandbox);
	let run_dir = finished_run(&sandbox);
	let call = notify_call(&sandbox, Exit::Ok, Some(&run_dir), MISSING_PROGRAM);
	let not_found = io::Error::from_raw_os_error(NO_SUCH_FILE);
	assert_eq!(
		recorded(&run_dir).unwrap().pop().unwrap().event,
		Event::Warn(Notice::from(prose!(
			"cannot notify: {}",
			io_error(&not_found)
		)))
	);
	let (_out, err) = replayed(&run_dir);
	assert!(err.ends_with(&call.err), "{err:?}");
	assert!(
		call.err.starts_with("warning: cannot notify: "),
		"{err}",
		err = call.err
	);
}

fn read_only_run(sandbox: &Sandbox) -> PathBuf {
	let run_dir = finished_run(sandbox);
	fs::set_permissions(
		run_dir.join("events.jsonl"),
		Permissions::from_mode(READ_ONLY),
	)
	.unwrap();
	run_dir
}

#[test]
fn read_only_log_warns_after_the_notification_is_sent() {
	let sandbox = Sandbox::new().unwrap();
	let run_dir = read_only_run(&sandbox);
	let call = notify_call(&sandbox, Exit::Ok, Some(&run_dir), LAUNCHED);
	assert_eq!(call.sent_list.len(), 1);
	assert_eq!(call.err, NOT_RECORDED);
}

#[test]
fn unsent_and_unrecorded_notification_warns_twice() {
	let mut sandbox = Sandbox::new().unwrap();
	installed_notify_send(&mut sandbox);
	let run_dir = read_only_run(&sandbox);
	let call = notify_call(&sandbox, Exit::Ok, Some(&run_dir), MISSING_PROGRAM);
	assert_eq!(
		call.err,
		format!("warning: cannot notify: No such file or directory (os error 2)\n{NOT_RECORDED}")
	);
}

#[test]
fn run_whose_log_folder_was_refused_is_not_told_again() {
	let sandbox = Sandbox::new().unwrap();
	let never_made = sandbox.dir.path().join("never-made");
	let call = notify_call(&sandbox, Exit::Ok, Some(&never_made), LAUNCHED);
	assert_eq!(call.sent_list.len(), 1);
	assert_eq!(call.err, "");
	assert!(!never_made.exists());
}

#[test]
fn run_whose_log_was_cut_is_not_told_again() {
	let sandbox = Sandbox::new().unwrap();
	let run_dir = finished_run(&sandbox);
	let event_file = run_dir.join("events.jsonl");
	let whole = fs::read(&event_file).unwrap();
	let first_line = whole.split_inclusive(|byte| *byte == b'\n').next().unwrap();
	for kept in [0, first_line.len(), first_line.len() + 5] {
		fs::write(&event_file, &whole[..kept]).unwrap();
		let call = notify_call(&sandbox, Exit::Ok, Some(&run_dir), LAUNCHED);
		assert_eq!(call.sent_list.len(), 1);
		assert_eq!(call.err, "");
		assert_eq!(fs::read(&event_file).unwrap(), whole[..kept]);
	}
}
