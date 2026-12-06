use super::pick_pointer::PickPointer;
use super::pick_run::PickRun;
use crate::fragment::Fragment;
use crate::run_dir::RunSummary;
use crate::style_key::StyleKey;

pub const GAP: StyleKey = StyleKey::new("pick.gap");
pub const POINTER: StyleKey = StyleKey::new("pick.pointer");

#[must_use]
pub fn pointer() -> Fragment {
	Fragment::from(PickPointer)
}

#[must_use]
pub fn run(summary: &RunSummary) -> Fragment {
	Fragment::from(PickRun(summary.clone()))
}
