use super::split_append::split_append;
use super::{Projection, Tty};
use crate::console::Mode;

pub(crate) fn mode_projection(mode: Mode, show_debug: bool) -> Box<dyn Projection> {
	if mode.live {
		let tty = Tty::new(mode.theme, mode.glyph, mode.color.stdout);
		Box::new(tty.showing_debug(show_debug))
	} else {
		Box::new(split_append(mode).showing_debug(show_debug))
	}
}
