use super::pick_pointer::PickPointer;
use crate::fragment::Fragment;
use crate::style_key::StyleKey;

pub const POINTER: StyleKey = StyleKey::new("pick.pointer");

#[must_use]
pub fn pointer() -> Fragment {
	Fragment::from(PickPointer)
}
