use std::os::fd::AsFd;

use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};

const COOKED: LocalModes = LocalModes::ICANON.union(LocalModes::ECHO);

pub(crate) fn switch_to_raw<F>(input: F)
where
	F: AsFd,
{
	let mut raw = tcgetattr(&input).unwrap();
	raw.local_modes.remove(COOKED);
	tcsetattr(&input, OptionalActions::Now, &raw).unwrap();
}

pub(crate) fn is_cooked<F>(input: F) -> bool
where
	F: AsFd,
{
	tcgetattr(input).unwrap().local_modes.contains(COOKED)
}
