use super::scope_leaf::ScopeLabel;
use crate::fragment::Fragment;
use crate::style_key::StyleKey;

pub const LABEL: StyleKey = StyleKey::new("scope.label");

#[must_use]
pub fn label(text: &str) -> Fragment {
	Fragment::from(ScopeLabel(text.to_owned()))
}
