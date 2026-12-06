use clap::ColorChoice;

use super::LiveChoice;
use crate::glyph::GlyphMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutputOption {
	pub color: Option<ColorChoice>,
	pub glyph: Option<GlyphMode>,
	pub live: Option<LiveChoice>,
	pub markup: bool,
}
