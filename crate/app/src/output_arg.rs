use clap::{ArgAction, Args, ColorChoice};
use ui::{GlyphMode, LiveChoice, OutputOption};

#[derive(Args, Clone, Copy, Debug)]
pub struct OutputArg {
	#[arg(
		long,
		global = true,
		value_name = "WHEN",
		help = "when to use color",
		display_order = 2,
		help_heading = "Output options"
	)]
	color: Option<ColorChoice>,
	#[arg(
		long = "glyphs",
		global = true,
		value_name = "SET",
		help = "icon set",
		display_order = 5,
		help_heading = "Output options"
	)]
	glyph: Option<GlyphMode>,
	#[arg(
		short,
		long,
		global = true,
		action = ArgAction::Help,
		help = "print help",
		display_order = 0
	)]
	help: Option<bool>,
	#[arg(
		long,
		global = true,
		value_name = "WHEN",
		help = "when to draw the live terminal view",
		display_order = 3,
		help_heading = "Output options",
		conflicts_with = "markup"
	)]
	live: Option<LiveChoice>,
	#[arg(
		long,
		global = true,
		help = "print styles as readable tags",
		display_order = 4,
		help_heading = "Output options"
	)]
	markup: bool,
	#[arg(
		short = 'V',
		long,
		action = ArgAction::Version,
		help = "print version",
		display_order = 1
	)]
	version: Option<bool>,
}

impl OutputArg {
	#[must_use]
	pub const fn option(&self) -> OutputOption {
		OutputOption {
			color: self.color,
			glyph: self.glyph,
			live: self.live,
			markup: self.markup,
		}
	}
}
