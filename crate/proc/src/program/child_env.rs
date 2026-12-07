use super::EnvSetting;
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

pub(super) fn child_env_list(env_list: &[EnvSetting], wiring: Wiring) -> Vec<EnvSetting> {
	let pager_list = PAGER_NAME_LIST
		.into_iter()
		.filter(|_| matches!(wiring, Wiring::Pty | Wiring::StderrPty))
		.map(|name| EnvSetting {
			name: name.into(),
			secret: false,
			value: PAGER.into(),
		});
	env_list.iter().cloned().chain(pager_list).collect()
}
