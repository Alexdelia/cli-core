use std::ffi::OsString;

use super::EnvSetting;
use super::env_base::EnvBase;
use super::wiring::Wiring;

const PAGER: &str = "cat";
const PAGER_NAME_LIST: [&str; 6] = [
	"PAGER",
	"GIT_PAGER",
	"PSQL_PAGER",
	"MANPAGER",
	"GH_PAGER",
	"SYSTEMD_PAGER",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ChildEnv {
	base: EnvBase,
	removed_list: Vec<OsString>,
	setting_list: Vec<EnvSetting>,
}

impl ChildEnv {
	pub(super) const fn clear(&mut self) {
		self.base = EnvBase::Cleared;
	}

	pub(super) const fn inherited() -> Self {
		Self {
			base: EnvBase::Inherited,
			removed_list: Vec::new(),
			setting_list: Vec::new(),
		}
	}

	pub(super) const fn is_cleared(&self) -> bool {
		matches!(self.base, EnvBase::Cleared)
	}

	pub(crate) fn list(&self, wiring: Wiring) -> Vec<EnvSetting> {
		let pager_list = PAGER_NAME_LIST
			.into_iter()
			.filter(|_| matches!(wiring, Wiring::Pty | Wiring::StderrPty))
			.map(|name| EnvSetting {
				name: name.into(),
				secret: false,
				value: PAGER.into(),
			});
		self.setting_list
			.iter()
			.cloned()
			.chain(pager_list)
			.collect()
	}

	pub(super) fn remove(&mut self, name: OsString) {
		self.setting_list.retain(|setting| setting.name != name);
		self.removed_list.retain(|removed| *removed != name);
		self.removed_list.push(name);
	}

	pub(crate) fn removed_list(&self) -> &[OsString] {
		&self.removed_list
	}

	pub(super) fn set(&mut self, name: OsString, value: OsString, secret: bool) {
		self.removed_list.retain(|removed| *removed != name);
		self.setting_list.push(EnvSetting {
			name,
			secret,
			value,
		});
	}

	pub(super) fn setting_list(&self) -> &[EnvSetting] {
		&self.setting_list
	}
}
