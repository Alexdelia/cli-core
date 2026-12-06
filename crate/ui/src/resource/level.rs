use crate::leaf::Leaf;
pub use crate::level::Level;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const ERROR: StyleKey = StyleKey::new("level.error");
pub const QUIET: StyleKey = StyleKey::new("level.quiet");
pub const WARN: StyleKey = StyleKey::new("level.warn");

impl Leaf for Level {
	const PATH: &'static str = "level";

	fn span_list(&self) -> Vec<Span> {
		let (style, word) = match *self {
			Self::Debug => (QUIET, "debug"),
			Self::Error => (ERROR, "error"),
			Self::Info => (QUIET, "info"),
			Self::Trace => (QUIET, "trace"),
			Self::Warn => (WARN, "warn"),
		};
		vec![Span::text(style, word)]
	}
}
