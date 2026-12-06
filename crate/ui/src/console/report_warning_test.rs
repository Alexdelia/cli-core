use super::report_warning;
use crate::event::Notice;
use crate::prose;
use crate::test_support::captured::captured;
use crate::test_support::preset_mode::{MARKUP, PLAIN};

#[test]
fn warning_goes_to_stderr_with_its_help() {
	let notice = Notice {
		help: Some(prose!("pass --force")),
		prose: prose!("careful"),
	};
	let mut captured = captured(None);
	report_warning(&mut captured.stdio, PLAIN, &notice).unwrap();
	report_warning(
		&mut captured.stdio,
		MARKUP,
		&Notice::from(prose!("careful")),
	)
	.unwrap();
	assert_eq!(captured.out.text().unwrap(), "");
	assert_eq!(
		captured.err.text().unwrap(),
		"warning: careful\nhelp: pass --force\n{keyword}warning{/}: careful\n"
	);
}
