use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt as _;

use proc::Program;
use proc::test_support::live_terminal::LiveTerminal;
use ui::TerminalSize;

use crate::exit_code::PASSED_EXIT;
use crate::scratch::{Scratch, text};
use crate::terminal_fixture::TERMINAL_SIZE;

const PARENT_SCENARIO: &str = r#"
"$1" exec --label probe -- bash -c '
	read -r pid _ _ parent group session _ </proc/$$/stat
	echo "$pid $parent $group $session"
' >/dev/null &
echo "$!"
wait "$!"
"#;
const SIGNAL_PROBE: &str = r#"
while read -r name value; do
	case $name in
	SigBlk: | SigIgn:) echo "$name $value" ;;
	esac
done </proc/$$/status
"#;
const BROKEN_PIPE: u64 = 1 << 12;
const ARGUMENT_PROBE: &str = r#"
[ $# = 4 ] && [ "$1" = 'a b' ] && [ "$2" = $'\xff\n' ] && [ -z "$3" ] && [ "$4" = --ctty ]
"#;

type Start = fn(&Program, TerminalSize) -> io::Result<LiveTerminal>;

#[test]
fn command_takes_the_place_of_its_launcher() {
	let scratch = Scratch::new();
	let assert = scratch.bash(PARENT_SCENARIO).assert().success();
	let demo = text(&assert.get_output().stdout);
	let probe = fs::read_to_string(scratch.latest_task_log("probe")).unwrap();
	let id_list: Vec<&str> = probe.split_whitespace().collect();
	let command = id_list[0];
	assert_eq!(id_list, [command, demo.trim(), command, command]);
}

#[test]
fn command_starts_with_the_signals_of_a_fresh_process() {
	let scratch = Scratch::new();
	let _assert = scratch
		.exec()
		.args(["--", "bash", "-c", SIGNAL_PROBE])
		.assert()
		.code(PASSED_EXIT);
	let probe = fs::read_to_string(scratch.latest_task_log("bash")).unwrap();
	let mask = |name: &str| {
		let value = probe.lines().find_map(|line| line.strip_prefix(name));
		u64::from_str_radix(value.unwrap().trim(), 16).unwrap()
	};
	assert_eq!(mask("SigBlk:"), 0, "{probe}");
	assert_eq!(mask("SigIgn:") & BROKEN_PIPE, 0, "{probe}");
}

#[test]
fn argument_of_any_byte_reaches_the_command() {
	let scratch = Scratch::new();
	let _assert = scratch
		.exec()
		.args(["--", "bash", "-c", ARGUMENT_PROBE, "bash", "a b"])
		.arg(OsStr::from_bytes(b"\xff\n"))
		.args(["", "--ctty"])
		.assert()
		.code(PASSED_EXIT);
}

async fn screen_of(launch: &[&str], start: Start) -> String {
	let scratch = Scratch::new();
	let program = scratch.terminal_demo(["launch-child"]).arg_list(launch);
	let run = start(&program, TERMINAL_SIZE)
		.unwrap()
		.finish()
		.await
		.unwrap();
	let screen = text(&run.screen);
	assert_eq!(run.code, Some(PASSED_EXIT), "{screen}");
	screen
}

#[tokio::test]
async fn command_takes_the_terminal_when_asked() {
	let script = "echo mine >/dev/tty";
	let screen = screen_of(
		&["--ctty", "--", "bash", "-c", script],
		LiveTerminal::start_answering,
	)
	.await;
	assert_eq!(screen, "mine\n");
}

#[tokio::test]
async fn command_leaves_the_terminal_alone_unless_asked() {
	let script = "{ : >/dev/tty; } 2>/dev/null || echo none";
	let screen = screen_of(&["--", "bash", "-c", script], LiveTerminal::start).await;
	assert_eq!(screen, "none\n");
}
