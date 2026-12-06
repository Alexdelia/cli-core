use super::catalog;
use super::demo_leaf::{DemoLeaf, DemoState};
use super::demo_theme::DEMO_BASE;
use crate::Fragment;

#[test]
fn catalog_writes_every_sample_in_four_mode() {
	let sample_list = [
		("demo", Fragment::from(DemoLeaf::new("x{y}"))),
		("demo_state ok", Fragment::from(DemoState::Ok)),
	];
	assert_eq!(
		catalog(&DEMO_BASE, &sample_list),
		[
			"demo",
			r"  nerd ansi   |\u{1b}[38;2;232;78;49m\u{1b}[1m\u{f417} \u{1b}[0m\u{1b}[35m\u{1b}[1mx{y}\u{1b}[0m|",
			r"  ascii ansi  |\u{1b}[35m\u{1b}[1mx{y}\u{1b}[0m|",
			"  plain       |x{y}|",
			"  markup      |{demo}x{{y}}{/}|",
			"demo_state ok",
			r"  nerd ansi   |\u{1b}[32m\u{1b}[1m\u{f058}\u{1b}[0m|",
			r"  ascii ansi  |\u{1b}[32m\u{1b}[1mOK\u{1b}[0m|",
			"  plain       |OK|",
			"  markup      |{demo_state}OK{/}|",
			"",
		]
		.join("\n")
	);
}
