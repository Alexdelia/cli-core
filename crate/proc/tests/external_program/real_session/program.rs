use std::env;
use std::path::PathBuf;

use proc::Program;

pub(crate) const PIPE_PROBE: &str = r#"
{ [ -t 1 ] || [ -t 2 ]; } && echo tty || echo pipe
pager="${PAGER-}${GIT_PAGER-}${PSQL_PAGER-}${MANPAGER-}${GH_PAGER-}${SYSTEMD_PAGER-}"
[ "$pager" = catcatcatcatcatcat ] && echo paged || echo unpaged
"#;

pub(crate) fn bash(script: &str) -> Program {
	Program::new("bash", "/").arg_list(["-c", script])
}

pub(crate) fn program_on_path(name: &str) -> PathBuf {
	let path = env::var_os("PATH").unwrap_or_default();
	env::split_paths(&path)
		.map(|dir| dir.join(name))
		.find(|candidate| candidate.is_file())
		.ok_or_else(|| format!("{name} is not on PATH"))
		.unwrap()
}
