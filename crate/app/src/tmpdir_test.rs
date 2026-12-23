use std::path::Path;

use crate::test_support::variable_lookup::variable_lookup;
use crate::tmpdir::lasting_tmpdir;

const SHELL_DIR: &str = "/tmp/nix-shell.a1B2c3";

#[test]
fn private_dir_of_a_nix_shell_is_ignored() {
	for shell in ["impure", "pure"] {
		let lookup = variable_lookup(&[
			("IN_NIX_SHELL", shell),
			("NIX_BUILD_TOP", SHELL_DIR),
			("TMPDIR", SHELL_DIR),
		]);
		assert_eq!(lasting_tmpdir(&lookup), None, "{shell}");
	}
}

#[test]
fn own_tmpdir_inside_a_nix_shell_is_kept() {
	for variable_list in [
		vec![
			("IN_NIX_SHELL", "impure"),
			("NIX_BUILD_TOP", SHELL_DIR),
			("TMPDIR", "/run/user/1000"),
		],
		vec![("IN_NIX_SHELL", "impure"), ("TMPDIR", "/run/user/1000")],
	] {
		assert_eq!(
			lasting_tmpdir(&variable_lookup(&variable_list)).as_deref(),
			Some(Path::new("/run/user/1000"))
		);
	}
}

#[test]
fn nix_build_sandbox_keeps_its_tmpdir() {
	for variable_list in [
		vec![("NIX_BUILD_TOP", "/build"), ("TMPDIR", "/build")],
		vec![
			("IN_NIX_SHELL", ""),
			("NIX_BUILD_TOP", "/build"),
			("TMPDIR", "/build"),
		],
	] {
		assert_eq!(
			lasting_tmpdir(&variable_lookup(&variable_list)).as_deref(),
			Some(Path::new("/build"))
		);
	}
}

#[test]
fn unset_tmpdir_stays_unset() {
	let lookup = variable_lookup(&[("IN_NIX_SHELL", "impure"), ("NIX_BUILD_TOP", SHELL_DIR)]);
	assert_eq!(lasting_tmpdir(&lookup), None);
}
