use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use app::test_support::sandbox::Sandbox;

const EXECUTABLE: u32 = 0o700;

pub(crate) fn installed_notify_send(sandbox: &mut Sandbox) {
	let folder = sandbox.dir.path().join("program");
	fs::create_dir_all(&folder).unwrap();
	let program = folder.join("notify-send");
	fs::write(&program, "").unwrap();
	fs::set_permissions(program, Permissions::from_mode(EXECUTABLE)).unwrap();
	sandbox.env.path = folder.into_os_string();
}
