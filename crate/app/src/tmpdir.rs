use std::ffi::OsString;
use std::path::PathBuf;

const NIX_BUILD_TOP: &str = "NIX_BUILD_TOP";
const NIX_SHELL: &str = "IN_NIX_SHELL";
const TMPDIR: &str = "TMPDIR";

pub(crate) fn lasting_tmpdir(lookup: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
	let in_nix_shell = lookup(NIX_SHELL).is_some_and(|value| !value.is_empty());
	let shell_dir = lookup(NIX_BUILD_TOP).filter(|_| in_nix_shell);
	lookup(TMPDIR)
		.filter(|tmpdir| shell_dir.as_ref() != Some(tmpdir))
		.map(PathBuf::from)
}
