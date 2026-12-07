use super::terminal_lease::TerminalLease;

pub(crate) enum TerminalAccess<'lease> {
	Absent,
	Background,
	Cancelled,
	Leased(TerminalLease<'lease>),
}

impl<'lease> TerminalAccess<'lease> {
	pub(super) fn lease(self) -> Option<TerminalLease<'lease>> {
		match self {
			Self::Leased(lease) => Some(lease),
			Self::Absent | Self::Background | Self::Cancelled => None,
		}
	}
}
