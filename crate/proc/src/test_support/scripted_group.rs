#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ScriptedGroup {
	Gone,
	#[default]
	LeavesWithChild,
	Lingers,
}
