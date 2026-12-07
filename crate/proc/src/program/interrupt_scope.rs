#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum InterruptScope {
	#[default]
	Group,
	Leader,
	LeaderChild,
}
