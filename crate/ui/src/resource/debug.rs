use super::debug_leaf::{DebugMessage, DebugTarget};
use crate::fragment::Fragment;
use crate::level::Level;
use crate::style_key::StyleKey;

pub const MESSAGE: StyleKey = StyleKey::new("debug.message");
pub const TARGET: StyleKey = StyleKey::new("debug.target");

#[must_use]
pub fn level(level: Level) -> Fragment {
	Fragment::from(level)
}

#[must_use]
pub fn target(text: &str) -> Fragment {
	Fragment::from(DebugTarget(text.to_owned()))
}

#[must_use]
pub fn message(text: &str) -> Fragment {
	Fragment::from(DebugMessage(text.to_owned()))
}
