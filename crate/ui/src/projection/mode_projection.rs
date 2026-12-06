use super::{Append, Projection, Tty};
use crate::console::Mode;
use crate::event::Stream;
use crate::layout::LineShape;

pub(crate) fn mode_projection(mode: Mode, show_debug: bool) -> Box<dyn Projection> {
	if mode.live {
		let tty = Tty::new(mode.theme, mode.glyph, mode.color.stdout);
		Box::new(tty.showing_debug(show_debug))
	} else {
		Box::new(split_append(mode).showing_debug(show_debug))
	}
}

fn split_append(mode: Mode) -> Append {
	Append::split(
		mode.serializer(Stream::Stdout),
		mode.serializer(Stream::Stderr),
		LineShape::Log,
		mode.stderr_shape,
	)
}
