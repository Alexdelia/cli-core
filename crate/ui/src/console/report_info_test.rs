use super::{Mode, report_info};
use crate::test_support::captured::captured;
use crate::test_support::preset_mode::{MARKUP, PLAIN};
use crate::{label, resource};

fn reported(mode: Mode) -> (String, String) {
	let mut captured = captured(None);
	let fragment_list = [
		resource::label(label!("restarting")),
		resource::label(label!("multi-simu")),
	];
	report_info(&mut captured.stdio, mode, &fragment_list).unwrap();
	(captured.out.text().unwrap(), captured.err.text().unwrap())
}

#[test]
fn info_goes_to_stdout_in_the_mode_shape() {
	assert_eq!(
		reported(PLAIN),
		("info: restarting multi-simu\n".to_owned(), String::new())
	);
	assert_eq!(
		reported(MARKUP).0,
		"{keyword}info{/}: {label}restarting{/} {label}multi-simu{/}\n"
	);
}
