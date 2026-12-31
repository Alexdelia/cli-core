use std::fs;

use proc::test_support::debug_record::debug_list;
use proc::{End, RunBound, RunHook, RunStop, SpawnErrorKind, UninheritedEnv, detach};
use tokio::sync::Notify;
use ui::{ChildExit, ChildLine, label};

use crate::real_session::{bash, real_session, warning_list};
use crate::replaced_launcher::{LauncherStyle, SECRET_NAME, inner_marker, passes_behind};

const INNER_TEST: &str = "foreign_launcher::run_beside_a_foreign_setsid";
const STOPPED_INNER_TEST: &str = "foreign_launcher::stopped_run_beside_a_foreign_setsid";
const SIGTERM: i32 = 15;

#[test]
#[ignore = "child of foreign_setsid_is_never_used, which puts a setsid of another kind on its PATH"]
fn run_beside_a_foreign_setsid() {
	let Some(marker) = inner_marker() else {
		return;
	};
	let refused = detach(&bash("exit 0"), UninheritedEnv::new(&[SECRET_NAME])).unwrap_err();
	assert_eq!(refused.kind, SpawnErrorKind::LauncherMissing);
	let text = refused.source.to_string();
	assert!(text.contains("is not the setsid of util-linux"), "{text}");
	let run = real_session(async |session| {
		let program = bash("echo ran; exit 4").capture_stdout();
		let _first = session
			.run(label!("first"), None, program.clone())
			.await
			.unwrap();
		let bound = RunBound {
			ends_leftover: true,
			..RunBound::default()
		};
		session
			.run_bounded(label!("bash"), None, program, bound)
			.await
			.unwrap()
	});
	assert_eq!(
		run.value.finished.end,
		End::Exited(Some(ChildExit::Code(4)))
	);
	assert_eq!(run.value.finished.stdout, b"ran\n");
	assert_eq!(run.value.leftover_list, []);
	let reason_list: Vec<String> = debug_list(&run.record_list)
		.into_iter()
		.map(|(_, message)| message)
		.filter(|message| message.contains("process group"))
		.collect();
	assert_eq!(reason_list.len(), 2, "{reason_list:?}");
	assert!(
		reason_list[0].contains("is not the setsid of util-linux"),
		"{reason_list:?}"
	);
	let warning = "no setsid of util-linux on PATH, a stopped command may leave processes behind";
	assert_eq!(warning_list(&run.record_list), [warning]);
	let asked = marker.with_file_name("asked");
	assert_eq!(fs::read_to_string(asked).unwrap(), "withheld\n");
}

#[test]
fn foreign_setsid_is_never_used() {
	passes_behind(&LauncherStyle::Foreign, INNER_TEST);
}

#[test]
#[ignore = "child of stop_needs_no_setsid, which puts a setsid of another kind on its PATH"]
fn stopped_run_beside_a_foreign_setsid() {
	if inner_marker().is_none() {
		return;
	}
	let up = Notify::new();
	let line = |_: &ChildLine| up.notify_one();
	let run = real_session(async |session| {
		let bound = RunBound {
			ends_leftover: true,
			hook: RunHook {
				line: &line,
				..RunHook::default()
			},
			stopped: Some(Box::pin(up.notified())),
			..RunBound::default()
		};
		session
			.run_bounded(label!("bash"), None, bash("echo up; exec sleep 100"), bound)
			.await
			.unwrap()
	});
	assert_eq!(run.value.stop, Some(RunStop::Stopped));
	assert_eq!(
		run.value.finished.end,
		End::Exited(Some(ChildExit::Signal(SIGTERM)))
	);
	assert_eq!(run.value.leftover_list, []);
}

#[test]
fn stop_needs_no_setsid() {
	passes_behind(&LauncherStyle::Foreign, STOPPED_INNER_TEST);
}
