use super::config_leaf::{ConfigKey, ConfigSource};
use crate::fragment::Fragment;
use crate::style_key::StyleKey;

pub const KEY: StyleKey = StyleKey::new("config.key");
pub const SOURCE: StyleKey = StyleKey::new("config.source");

#[must_use]
pub fn key(name: &str) -> Fragment {
	Fragment::from(ConfigKey(name.to_owned()))
}

#[must_use]
pub fn source(text: &str) -> Fragment {
	Fragment::from(ConfigSource(text.to_owned()))
}
