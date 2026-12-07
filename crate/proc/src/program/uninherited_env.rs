#[cfg(test)]
use super::Program;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UninheritedEnv(&'static [&'static str]);

impl UninheritedEnv {
	pub const NONE: Self = Self(&[]);

	#[must_use]
	pub const fn name_list(self) -> &'static [&'static str] {
		self.0
	}

	#[must_use]
	pub const fn new(name_list: &'static [&'static str]) -> Self {
		Self(name_list)
	}
}

#[cfg(test)]
pub(crate) fn uninherited_name_list(
	uninherited: UninheritedEnv,
	program: &Program,
) -> impl Iterator<Item = &'static str> {
	uninherited.name_list().iter().copied().filter(|name| {
		program
			.env_list()
			.iter()
			.all(|setting| setting.name != *name)
	})
}
