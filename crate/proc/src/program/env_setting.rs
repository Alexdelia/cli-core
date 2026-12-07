use std::ffi::OsString;
use std::fmt::{self, Debug, Formatter};

use ui::EnvOverride;

#[derive(Clone, PartialEq, Eq)]
pub struct EnvSetting {
	pub name: OsString,
	pub secret: bool,
	pub value: OsString,
}

impl EnvSetting {
	#[must_use]
	pub fn recorded(&self) -> EnvOverride {
		EnvOverride {
			name: self.name.to_string_lossy().into_owned(),
			value: (!self.secret).then(|| self.value.to_string_lossy().into_owned()),
		}
	}
}

impl Debug for EnvSetting {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		let mut debug = f.debug_struct("EnvSetting");
		let named = debug.field("name", &self.name);
		if self.secret {
			named.field("secret", &self.secret).finish_non_exhaustive()
		} else {
			named
				.field("value", &self.value)
				.field("secret", &self.secret)
				.finish()
		}
	}
}
