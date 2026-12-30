use std::ffi::OsStr;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use super::launcher_search::setsid_on;
use crate::program::UninheritedEnv;
use crate::runner::{SpawnErrorKind, spawn_refusal_help, spawn_refusal_prose};
use crate::test_support::plain_prose::plain_prose;

fn refusal(search_path: &OsStr) -> (String, String) {
	let error = setsid_on(search_path, UninheritedEnv::NONE).unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::LauncherMissing);
	let help = spawn_refusal_help(&error).unwrap();
	assert_eq!(plain_prose(help), "install util-linux");
	(
		error.source.to_string(),
		plain_prose(spawn_refusal_prose(&["tool".to_owned()], &error)),
	)
}

#[test]
fn setsid_missing_from_the_path_is_told() {
	let tmp = tempfile::tempdir().unwrap();
	for search_path in [tmp.path().as_os_str(), OsStr::new("")] {
		assert_eq!(
			refusal(search_path),
			(
				"no setsid on PATH".to_owned(),
				"cannot run tool: no setsid on PATH".to_owned()
			)
		);
	}
}

#[test]
fn setsid_that_does_not_launch_is_named() {
	let tmp = tempfile::tempdir().unwrap();
	let path = tmp.path().join("setsid");
	fs::write(&path, "#!/lost/interpreter\n").unwrap();
	fs::set_permissions(&path, Permissions::from_mode(0o755)).unwrap();
	let reason = format!(
		"{path} is not the setsid of util-linux",
		path = path.display()
	);
	assert_eq!(
		refusal(tmp.path().as_os_str()),
		(reason.clone(), format!("cannot run tool: {reason}"))
	);
}
