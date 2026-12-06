use crate::resource::debug::{message, target};
use crate::test_support::shown::{markup, plain};

#[test]
fn target_and_message_show_control_character() {
	assert_eq!(plain(target("a\nb")), "a\\nb");
	assert_eq!(plain(message("c\x1b[31m")), "c\\e[31m");
	assert_eq!(markup(message("cache hit")), "{debug.message}cache hit{/}");
}
