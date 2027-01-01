use std::env;

use proc::Program;
use proc::test_support::live_terminal::LiveTerminal;
use ui::TerminalSize;

const SIZE: TerminalSize = TerminalSize { rows: 24, cols: 80 };
const RESIZED: TerminalSize = TerminalSize {
	rows: 30,
	cols: 100,
};

fn bash(script: &str) -> Program {
	Program::new("bash", "/")
		.arg_list(["-c", script])
		.env("PATH", env::var_os("PATH").unwrap_or_default())
}

fn shown(screen: &[u8], text: &str) -> bool {
	String::from_utf8_lossy(screen).contains(text)
}

#[tokio::test]
async fn finished_program_leaves_its_screen_and_code() {
	let program = bash("[ -t 1 ] && echo tty; exit 3");
	let run = LiveTerminal::start(&program, SIZE)
		.unwrap()
		.finish()
		.await
		.unwrap();
	assert!(shown(&run.screen, "tty"));
	assert_eq!(run.code, Some(3_i32));
	assert!(run.cooked);
}

#[tokio::test]
async fn answering_terminal_hands_keys_to_the_program() {
	let program = bash("read -r line; echo \"got:$line\"");
	let mut terminal = LiveTerminal::start_answering(&program, SIZE).unwrap();
	terminal.press(b"abc\n").unwrap();
	terminal
		.read_until(|screen| shown(screen, "got:abc"))
		.await
		.unwrap();
	let run = terminal.finish().await.unwrap();
	assert_eq!(run.code, Some(0_i32));
}

#[tokio::test]
async fn program_going_raw_is_seen_raw() {
	let program = bash("stty -icanon -echo <&1; exec sleep 30");
	let mut terminal = LiveTerminal::start(&program, SIZE).unwrap();
	terminal.until_raw().await.unwrap();
	assert!(!terminal.is_cooked().unwrap());
	terminal.terminate().unwrap();
	let run = terminal.finish().await.unwrap();
	assert_eq!(run.code, None);
}

#[tokio::test]
async fn program_ending_before_raw_mode_is_reported() {
	let mut terminal = LiveTerminal::start(&bash("exit 0"), SIZE).unwrap();
	let error = terminal.until_raw().await.unwrap_err();
	assert!(
		error.to_string().contains("ended before raw mode"),
		"{error}"
	);
}

#[tokio::test]
async fn resize_reaches_the_program() {
	let program = bash(
		"trap 'stty size <&1; exit 0' WINCH; echo ready; while ((SECONDS < 30)); do sleep 0.05; done",
	);
	let mut terminal = LiveTerminal::start(&program, SIZE).unwrap();
	terminal
		.read_until(|screen| shown(screen, "ready"))
		.await
		.unwrap();
	terminal.resize(RESIZED).unwrap();
	let run = terminal.finish().await.unwrap();
	assert!(
		shown(&run.screen, "30 100"),
		"{:?}",
		String::from_utf8_lossy(&run.screen)
	);
}

#[tokio::test]
async fn signalling_a_reaped_program_is_an_error() {
	let mut terminal = LiveTerminal::start(&bash("exit 0"), SIZE).unwrap();
	drop(terminal.until_raw().await.unwrap_err());
	assert!(terminal.terminate().is_err());
	assert!(terminal.resize(RESIZED).is_err());
}
