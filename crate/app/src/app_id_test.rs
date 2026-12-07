use crate::test_support::demo_app::DEMO;

#[test]
fn variable_joins_the_prefix_and_the_suffix() {
	assert_eq!(DEMO.variable("LOG"), "DEMO_LOG");
	assert_eq!(DEMO.variable("GLYPHS"), "DEMO_GLYPHS");
}
