use ui::label;

use crate::RunChoice;

#[test]
fn digit_selector_is_a_run_name() {
	for run in ["2", "2026-10-23", "0x", "latest"] {
		assert_eq!(
			RunChoice::parse(run),
			Ok(RunChoice::Run(run.to_owned())),
			"{run}"
		);
	}
}

#[test]
fn other_selector_is_a_process() {
	assert_eq!(
		RunChoice::parse("hello-world"),
		Ok(RunChoice::Process(label!("hello-world")))
	);
	assert_eq!(
		RunChoice::parse("latest-x"),
		Ok(RunChoice::Process(label!("latest-x")))
	);
}

#[test]
fn selector_neither_run_nor_label_is_refused() {
	assert_eq!(
		RunChoice::parse("Hello"),
		Err("'Hello' is neither a run nor a tool name".to_owned())
	);
	assert_eq!(
		RunChoice::parse(""),
		Err("'' is neither a run nor a tool name".to_owned())
	);
}
