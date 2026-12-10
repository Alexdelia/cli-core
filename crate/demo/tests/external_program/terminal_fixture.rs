use ui::TerminalSize;

pub(crate) const TERMINAL_SIZE: TerminalSize = TerminalSize { rows: 24, cols: 80 };
pub(crate) const ESC: u8 = 0x1b;

pub(crate) fn holds(screen: &[u8], needle: &[u8]) -> bool {
	screen.windows(needle.len()).any(|window| window == needle)
}
