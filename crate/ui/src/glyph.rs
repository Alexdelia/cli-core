use clap::ValueEnum;
use clap::builder::PossibleValue;

const LINUX_CONSOLE_TERM: &str = "linux";
const NERD_ENV_VALUE: &str = "nerd";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphMode {
	Ascii,
	Nerd,
}

impl GlyphMode {
	#[must_use]
	pub fn detect(
		glyph_env: Option<&str>,
		tty_projection_active: bool,
		term: Option<&str>,
		glyph_override: Option<Self>,
	) -> Self {
		let nerd_allowed = glyph_env == Some(NERD_ENV_VALUE)
			&& tty_projection_active
			&& term != Some(LINUX_CONSOLE_TERM);
		glyph_override.unwrap_or(if nerd_allowed {
			Self::Nerd
		} else {
			Self::Ascii
		})
	}
}

impl ValueEnum for GlyphMode {
	fn to_possible_value(&self) -> Option<PossibleValue> {
		let value = match *self {
			Self::Ascii => PossibleValue::new("ascii").help("plain ASCII icons"),
			Self::Nerd => PossibleValue::new(NERD_ENV_VALUE).help("nerd font icons"),
		};
		Some(value)
	}

	fn value_variants<'variant>() -> &'variant [Self] {
		&[Self::Nerd, Self::Ascii]
	}
}
