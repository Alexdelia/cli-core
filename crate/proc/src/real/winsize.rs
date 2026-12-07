use rustix::termios::Winsize;
use ui::TerminalSize;

pub(crate) const fn winsize(size: TerminalSize) -> Winsize {
	Winsize {
		ws_row: size.rows,
		ws_col: size.cols,
		ws_xpixel: 0,
		ws_ypixel: 0,
	}
}
