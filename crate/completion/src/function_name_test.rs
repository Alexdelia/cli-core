use app::AppId;
use app::test_support::demo_app::DEMO;

use crate::function_name;

#[test]
fn function_names_replace_the_dash() {
	let app = AppId {
		name: "my-app",
		..DEMO
	};
	assert_eq!(function_name(app, "complete"), "_my_app_complete");
}

#[test]
fn function_name_keeps_a_plain_name() {
	assert_eq!(function_name(DEMO, "greet_jump"), "_demo_greet_jump");
}
