use std::io;
use std::path::Path;

use ui::Notice;
use ui::prose;
use ui::test_support::captured::{captured, failing};
use ui::test_support::preset_mode::PLAIN;

use super::Refusal;
use crate::Exit;

#[test]
fn refusal_reports_its_notice_and_exit() {
	let notice = Notice {
		help: Some(prose!("try again")),
		prose: prose!("it broke"),
	};
	let refusal = Refusal::new(notice.clone(), Exit::Unavailable);
	assert_eq!(refusal.notice(), &notice);
	assert_eq!(refusal.exit(), Exit::Unavailable);
	let mut live = captured(None);
	assert_eq!(refusal.reported(&mut live.stdio, PLAIN), Exit::Unavailable);
	let text = live.err.text().unwrap_or_default();
	assert!(text.starts_with("error: it broke\n"), "{text:?}");
	assert!(text.contains("try again"), "{text:?}");
}

#[test]
fn unwritable_stderr_makes_the_refusal_an_io_error() {
	let refusal = Refusal::new(Notice::from(prose!("it broke")), Exit::Usage);
	let mut stdio = failing(None, Some(0));
	assert_eq!(refusal.reported(&mut stdio, PLAIN), Exit::IoError);
}

#[test]
fn unreadable_names_the_path() {
	let error = io::Error::from(io::ErrorKind::PermissionDenied);
	let refusal = Refusal::unreadable(Path::new("/etc/demo.toml"), &error);
	assert_eq!(refusal.exit(), Exit::IoError);
	let mut live = captured(None);
	let _exit = refusal.reported(&mut live.stdio, PLAIN);
	let text = live.err.text().unwrap_or_default();
	assert!(text.contains("cannot read /etc/demo.toml: "), "{text:?}");
	assert!(text.contains(&error.to_string()), "{text:?}");
}
