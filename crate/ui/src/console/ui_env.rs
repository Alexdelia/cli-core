use super::ColorEnv;

const DUMB_TERM: &str = "dumb";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiEnv {
	pub claude_code: bool,
	pub color: ColorEnv,
	pub glyph: Option<String>,
	pub term: Option<String>,
}

impl UiEnv {
	pub(crate) fn is_dumb(&self) -> bool {
		self.term.as_deref() == Some(DUMB_TERM)
	}
}
