use ui::prose;
use ui::test_support::captured::{captured, failing};
use ui::test_support::preset_mode::PLAIN;
use ui::{Notice, Prose};

use super::{fail, fail_with_help};
use crate::Exit;

#[test]
fn fail_reports_its_prose_and_returns_its_exit() {
	let mut live = captured(None);
	let exit = fail(&mut live.stdio, PLAIN, &prose!("it broke"), Exit::Usage);
	assert_eq!(exit, Exit::Usage);
	assert_eq!(live.err.text().as_deref(), Some("error: it broke\n"));
	assert_eq!(live.out.text().as_deref(), Some(""));
}

#[test]
fn fail_with_help_reports_the_help_line() {
	let mut live = captured(None);
	let notice = Notice {
		help: Some(prose!("try again")),
		prose: prose!("it broke"),
	};
	let exit = fail_with_help(&mut live.stdio, PLAIN, &notice, Exit::TempFail);
	assert_eq!(exit, Exit::TempFail);
	let text = live.err.text().unwrap_or_default();
	assert!(text.starts_with("error: it broke\n"), "{text:?}");
	assert!(text.contains("try again"), "{text:?}");
}

#[test]
fn unwritable_stderr_is_an_io_error() {
	let mut stdio = failing(None, Some(0));
	let prose: Prose = prose!("it broke");
	assert_eq!(fail(&mut stdio, PLAIN, &prose, Exit::Usage), Exit::IoError);
}
