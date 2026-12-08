use std::fs;

use proc::Program;
use proc::test_support::live_terminal::LiveTerminal;

use crate::event_check::{PARTIAL, is_partial, overrides_pager};
use crate::exit_code::PASSED_EXIT;
use crate::scratch::{Scratch, text};
use crate::terminal_fixture::{TERMINAL_SIZE, holds};

const ESC: u8 = 0x1b;
const RED: &[u8] = b"\x1b[31mred\x1b[0m";
const PROBE_EXIT: i32 = 3;
const TERMINAL_WORD: &str = "terminal";
const TERMINAL_PROBE: &str = r#"
if [ -t 1 ]; then
	printf '\033[31m%s%s\033[0m\n' ter minal
else
	printf '%s%s\n' pi pe
fi
exit "$1"
"#;

const PROGRESS_SCRIPT: &str = r#"
[ -t 1 ] && [ -t 2 ] && printf '\033[31mred\033[0m\n'
printf '%s/%s\r' 1 2
for _ in $(seq 1000); do
	[ -e "$1" ] && break
	sleep 0.01
done
printf '\rdone\n'
"#;

async fn plain_terminal_run(scratch: &Scratch, base: Program) {
	let program = base
		.arg_list(["--", "bash", "-c", TERMINAL_PROBE, "bash"])
		.arg(PROBE_EXIT.to_string());
	let run = LiveTerminal::start(&program, TERMINAL_SIZE)
		.unwrap()
		.finish()
		.await
		.unwrap();
	let screen = text(&run.screen);
	assert_eq!(run.code, Some(PROBE_EXIT), "{screen}");
	let terminal_line = format!("bash | {TERMINAL_WORD}");
	assert!(screen.lines().any(|line| line == terminal_line), "{screen}");
	assert!(!screen.contains('\x1b'), "{screen}");
	assert_eq!(
		fs::read_to_string(scratch.latest_run_log()).unwrap(),
		screen
	);
	assert_eq!(
		fs::read_to_string(scratch.latest_task_log("bash")).unwrap(),
		format!("{TERMINAL_WORD}\n")
	);
}

#[tokio::test]
async fn exec_on_a_terminal_gives_the_child_a_terminal() {
	let scratch = Scratch::new();
	let marker = scratch.path().join("partial.seen");
	let program = scratch
		.terminal_demo(["exec", "--", "bash", "-c", PROGRESS_SCRIPT, "bash"])
		.arg(&marker);
	let mut terminal = LiveTerminal::start(&program, TERMINAL_SIZE).unwrap();
	terminal
		.read_until(|screen| holds(screen, RED) && holds(screen, PARTIAL.as_bytes()))
		.await
		.unwrap();
	fs::write(&marker, "").unwrap();
	let run = terminal.finish().await.unwrap();
	let screen = String::from_utf8_lossy(&run.screen);
	assert_eq!(run.code, Some(PASSED_EXIT), "{screen}");
	assert!(holds(&run.screen, RED), "{screen}");
	let task_log = fs::read(scratch.latest_task_log("bash")).unwrap();
	assert_eq!(text(&task_log), "red\ndone\n");
	assert!(!task_log.contains(&ESC));
	assert!(!fs::read(scratch.latest_run_log()).unwrap().contains(&ESC));
	assert!(scratch.event_list().iter().any(is_partial));
}

#[tokio::test]
async fn exec_under_claude_code_gets_a_terminal() {
	let scratch = Scratch::new();
	let program = scratch.terminal_demo(["exec"]).env("CLAUDECODE", "1");
	plain_terminal_run(&scratch, program).await;
	assert!(scratch.event_list().iter().any(overrides_pager));
}

#[tokio::test]
async fn exec_with_live_never_gets_a_terminal() {
	let scratch = Scratch::new();
	let program = scratch.terminal_demo(["exec", "--live", "never", "--color", "never"]);
	plain_terminal_run(&scratch, program).await;
}

#[tokio::test]
async fn claude_code_run_is_plain() {
	let scratch = Scratch::new();
	let program = scratch
		.terminal_demo(["exec", "--", "echo", "hi"])
		.env("CLAUDECODE", "1");
	let run = LiveTerminal::start(&program, TERMINAL_SIZE)
		.unwrap()
		.finish()
		.await
		.unwrap();
	let screen = text(&run.screen);
	assert_eq!(run.code, Some(PASSED_EXIT), "{screen}");
	assert!(
		screen.lines().any(|line| line.starts_with("OK echo hi ")),
		"{screen}"
	);
	assert!(!screen.contains('\x1b'), "{screen}");
	assert!(!screen.contains("[y/N]"), "{screen}");
	assert_eq!(
		fs::read_to_string(scratch.latest_run_log()).unwrap(),
		screen
	);
}
