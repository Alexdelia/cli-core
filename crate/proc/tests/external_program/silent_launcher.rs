use std::ffi::OsString;

use proc::{End, OwnLauncher};
use ui::{ChildExit, label};

use crate::real_session::{bash, real_session};

const SILENT: OwnLauncher = OwnLauncher::new(&["launch-child"]);

#[test]
fn registered_launcher_that_does_not_answer_is_not_used() {
	assert_eq!(SILENT.enter(&[OsString::from("demo")]), None);
	let run = real_session(async |session| {
		let program = bash("echo ran; exit 4").capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(4))));
	assert_eq!(run.value.stdout, b"ran\n");
}
