use super::interaction::Interaction;
use super::screen::Screen;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wiring {
	Attached,
	Passthrough,
	Pipe,
	Pty,
	StderrPty,
}

impl Wiring {
	pub(super) const fn of(interaction: Interaction, screen: Screen, capture_stdout: bool) -> Self {
		match (interaction, screen) {
			(Interaction::Attached, _) => Self::Attached,
			(Interaction::Passthrough, Screen::Interactive) => Self::Passthrough,
			(_, Screen::Pipe) => Self::Pipe,
			_ if capture_stdout => Self::StderrPty,
			_ => Self::Pty,
		}
	}
}
