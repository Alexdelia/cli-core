use super::FollowEnd;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadyEnd {
	Ended(FollowEnd),
	Ready,
}
