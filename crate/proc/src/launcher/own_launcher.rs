use std::ffi::OsString;
use std::sync::OnceLock;

use super::launch::Launch;

static REGISTERED: OnceLock<OwnLauncher> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnLauncher {
	word_list: &'static [&'static str],
}

impl OwnLauncher {
	#[must_use]
	pub fn enter(self, argument_list: &[OsString]) -> Option<Launch> {
		let launch = self.launch(argument_list);
		if launch.is_none() && !self.word_list.is_empty() {
			let _: &Self = REGISTERED.get_or_init(|| self);
		}
		launch
	}

	fn launch(self, argument_list: &[OsString]) -> Option<Launch> {
		argument_list
			.get(1..)
			.and_then(|given_list| given_list.split_at_checked(self.word_list.len()))
			.filter(|given| !given.0.is_empty() && given.0 == self.word_list)
			.map(|(_, told_list)| Launch::told(told_list))
	}

	#[must_use]
	pub const fn new(word_list: &'static [&'static str]) -> Self {
		Self { word_list }
	}

	pub(super) fn registered() -> Option<Self> {
		REGISTERED.get().copied()
	}

	pub(super) const fn word_list(self) -> &'static [&'static str] {
		self.word_list
	}
}
