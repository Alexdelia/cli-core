use std::io::ErrorKind;

use ui::TerminalSize;

use super::live_terminal::{LiveTerminal, TerminalRun};
use crate::program::Program;

const SIZE: TerminalSize = TerminalSize { rows: 24, cols: 80 };

#[tokio::test]
async fn missing_program_does_not_start() {
	let program = Program::new("demo-no-such-program", "/");
	let started = LiveTerminal::start(&program, SIZE).unwrap_err();
	let answering = LiveTerminal::start_answering(&program, SIZE).unwrap_err();
	assert_eq!(started.kind(), ErrorKind::NotFound);
	assert_eq!(answering.kind(), ErrorKind::NotFound);
}

#[test]
fn terminal_run_compares_by_value() {
	let run = || TerminalRun {
		code: Some(0_i32),
		cooked: true,
		screen: b"done".to_vec(),
	};
	assert_eq!(run(), run());
}
