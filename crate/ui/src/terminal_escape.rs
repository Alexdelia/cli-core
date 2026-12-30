const ERASE_BELOW: &str = "\x1b[J";

pub(crate) const AUTOWRAP_OFF: &str = "\x1b[?7l";
pub(crate) const AUTOWRAP_ON: &str = "\x1b[?7h";
pub(crate) const CURSOR_SHOWN: &str = "\x1b[?25h";
#[cfg(feature = "report")]
pub(crate) const EMPTY_SCREEN: &str = "\x1b[H\x1b[J";
pub(crate) const LINE_END: &str = "\r\n";

pub(crate) fn erase_live_region(height: usize) -> String {
	match height {
		0 => String::new(),
		1 => format!("\r{ERASE_BELOW}"),
		_ => format!("\x1b[{}F{ERASE_BELOW}", height.saturating_sub(1)),
	}
}
