use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::piece::Piece;

pub(super) fn space_led<I>(fragment_list: I) -> impl Iterator<Item = Piece>
where
	I: IntoIterator<Item = Fragment>,
{
	fragment_list
		.into_iter()
		.flat_map(|fragment| [Piece::Joint(Joint::Space), Piece::Fragment(fragment)])
}

pub(super) fn space_joined<I>(fragment_list: I) -> impl Iterator<Item = Piece>
where
	I: IntoIterator<Item = Fragment>,
{
	space_led(fragment_list).skip(1)
}
