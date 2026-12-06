use super::captured::captured;
use crate::console::Terminal;
use crate::event::TerminalSize;

#[test]
fn sized_capture_is_a_terminal_on_both_stream() {
	let sized = captured(Some((24, 80)));
	assert_eq!(
		*sized.stdio.terminal(),
		Terminal {
			is_terminal: true,
			size: Some(TerminalSize { cols: 80, rows: 24 }),
			stderr_is_terminal: true,
		}
	);
	assert_eq!(*captured(None).stdio.terminal(), Terminal::default());
}
