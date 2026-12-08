use crate::test_support::demo_app::DEMO;
use crate::unaugmented;

#[test]
fn unaugmented_keeps_the_command() {
	let mut raw = clap::Command::new("raw").about("kept");
	let mut kept = unaugmented(raw.clone(), DEMO);
	assert_eq!(kept.get_name(), "raw");
	assert_eq!(
		kept.get_about().map(ToString::to_string).as_deref(),
		Some("kept")
	);
	assert_eq!(
		kept.render_long_help().to_string(),
		raw.render_long_help().to_string()
	);
}
