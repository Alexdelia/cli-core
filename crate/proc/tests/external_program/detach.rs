use std::env;
use std::fs;
use std::iter;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use proc::{Launched, Program, SpawnErrorKind, UninheritedEnv, detach};

use crate::real_session::{current_thread_runtime, program_on_path};

const PROBE_INTERVAL: Duration = Duration::from_millis(10);
const PROBE_COUNT: usize = 500;

fn wait_for_content(path: &Path) -> String {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	for _ in 0..PROBE_COUNT {
		if let Ok(content) = fs::read_to_string(path)
			&& content.ends_with('\n')
		{
			return content;
		}
		runtime.block_on(clock.sleep(PROBE_INTERVAL));
	}
	panic!("file never appeared")
}

fn exited_within(launched: &Launched) -> bool {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	for _ in 0..PROBE_COUNT {
		if launched.exited() {
			return true;
		}
		runtime.block_on(clock.sleep(PROBE_INTERVAL));
	}
	false
}

fn started(program: &Program) {
	drop(detach(program, UninheritedEnv::NONE).unwrap());
}

fn sh(script: &str) -> Program {
	Program::new("sh", "/").arg_list(["-c", script])
}

#[test]
fn detached_child_outlives_the_caller() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	let clock = SystemClock::start();
	started(&sh(&format!("sleep 1; echo done > {}", marker.display())));
	assert!(clock.elapsed() < Duration::from_millis(500));
	assert!(!marker.exists());
	assert_eq!(wait_for_content(&marker), "done\n");
}

#[test]
fn detached_child_has_its_own_session() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	started(&sh(&format!(
		"echo \"$(ps -o sid= -p $$ | tr -d ' ') $$\" > {}",
		marker.display()
	)));
	let content = wait_for_content(&marker);
	let (sid, pid) = content.trim().split_once(' ').expect("two fields");
	assert_eq!(sid, pid);
}

#[test]
fn detached_child_gets_cwd_and_env() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	let program = Program::new("sh", tmp.path())
		.env("DETACH_PROBE", "seen")
		.arg_list([
			"-c",
			&format!("echo \"$PWD $DETACH_PROBE\" > {}", marker.display()),
		]);
	started(&program);
	let content = wait_for_content(&marker);
	assert_eq!(
		content.trim(),
		format!("{} seen", tmp.path().canonicalize().unwrap().display())
	);
}

#[test]
fn detached_child_has_null_standard_stream() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	started(&sh(&format!(
		"readlink /proc/$$/fd/0 /proc/$$/fd/1 /proc/$$/fd/2 | sort -u > {}",
		marker.display()
	)));
	assert_eq!(wait_for_content(&marker), "/dev/null\n");
}

#[test]
fn detached_child_reads_the_given_stdin_bytes() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	started(&sh(&format!("cat > {path}", path = marker.display())).stdin_bytes("given\n"));
	assert_eq!(wait_for_content(&marker), "given\n");
}

#[test]
fn detached_missing_program_is_not_found() {
	let error = detach(
		&Program::new("demo-no-such-program", "/"),
		UninheritedEnv::NONE,
	)
	.unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::NotFound);
}

#[test]
fn detached_plain_file_is_not_executable() {
	let tmp = tempfile::tempdir().unwrap();
	let plain = tmp.path().join("plain");
	fs::write(&plain, b"").unwrap();
	let error = detach(&Program::new(&plain, "/"), UninheritedEnv::NONE).unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::NotExecutable);
}

#[test]
fn detached_with_a_program_path_without_the_launcher_still_runs() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	let program = Program::new(program_on_path("sh"), "/")
		.env("PATH", "")
		.arg_list(["-c", &format!("echo ran > {}", marker.display())]);
	started(&program);
	assert_eq!(wait_for_content(&marker), "ran\n");
}

#[test]
fn detached_program_is_looked_up_on_the_program_path() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	let tool = tmp.path().join("probe-tool");
	fs::write(
		&tool,
		format!(
			"#!{}\necho found > {}\n",
			program_on_path("sh").display(),
			marker.display()
		),
	)
	.unwrap();
	fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
	let inherited = env::var_os("PATH").unwrap_or_default();
	let search_path =
		env::join_paths(iter::once(tmp.path().to_path_buf()).chain(env::split_paths(&inherited)))
			.unwrap();
	started(&Program::new("probe-tool", "/").env("PATH", search_path));
	assert_eq!(wait_for_content(&marker), "found\n");
}

#[test]
fn detached_child_is_running_until_it_exits() {
	let tmp = tempfile::tempdir().unwrap();
	let stop = tmp.path().join("stop");
	let launched = detach(
		&sh(&format!(
			"round=0; while [ ! -e {} ] && [ $round -lt 3000 ]; do round=$((round + 1)); sleep 0.01; done",
			stop.display()
		)),
		UninheritedEnv::NONE,
	)
	.unwrap();
	assert!(!launched.exited());
	fs::write(&stop, b"").unwrap();
	assert!(exited_within(&launched));
	assert!(launched.exited());
}

#[test]
fn zombie_child_counts_as_exited() {
	let launched = detach(&sh("exit 0"), UninheritedEnv::NONE).unwrap();
	assert!(exited_within(&launched));
	assert!(launched.exited());
}
