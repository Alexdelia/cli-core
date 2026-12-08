use app::test_support::demo_app::DEMO;

use crate::test_support::sandbox::Sandbox;
use crate::{ConfigView as _, EmptyView};

#[test]
fn empty_view_has_no_key() {
	let sandbox = Sandbox::new().unwrap();
	sandbox.write("[run]\nage = \"2d\"\n").unwrap();
	assert_eq!(EmptyView.show(DEMO, &sandbox.env), Ok(String::new()));
	assert_eq!(EmptyView.template(), "");
}
