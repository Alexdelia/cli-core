use std::io;

use proc::{SpawnError, SpawnErrorKind};
use ui::prose;
use ui::resource::{command, io_error};

use crate::send_refusal::send_refusal;

#[test]
fn notification_without_a_launcher_says_what_to_install() {
	let source = || io::Error::from(io::ErrorKind::NotFound);
	let notice = send_refusal(&SpawnError {
		kind: SpawnErrorKind::LauncherMissing,
		source: source(),
	});
	assert_eq!(notice.help, Some(prose!("install util-linux")));
	assert_eq!(
		notice.prose,
		prose!(
			"cannot run {}: {}",
			command(&["notify-send"]),
			io_error(&source())
		)
	);
}
