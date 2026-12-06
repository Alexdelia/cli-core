use super::Append;
use crate::console::Mode;
use crate::event::Stream;
use crate::layout::LineShape;

pub(super) fn split_append(mode: Mode) -> Append {
	Append::split(
		mode.serializer(Stream::Stdout),
		mode.serializer(Stream::Stderr),
		LineShape::Log,
		mode.stderr_shape,
	)
}
