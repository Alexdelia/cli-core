use crate::console::{Mode, StreamColor};
use crate::core_theme::THEME;
use crate::glyph::GlyphMode;
use crate::layout::LineShape;

pub const PLAIN: Mode = Mode {
	color: StreamColor {
		stderr: false,
		stdout: false,
	},
	glyph: GlyphMode::Ascii,
	live: false,
	markup: false,
	stderr_shape: LineShape::Log,
	theme: &THEME,
};

pub const MARKUP: Mode = Mode {
	markup: true,
	..PLAIN
};

pub const TTY: Mode = Mode {
	color: StreamColor {
		stderr: true,
		stdout: true,
	},
	live: true,
	stderr_shape: LineShape::Terminal,
	..PLAIN
};
