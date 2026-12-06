use crate::resource::config::{key, source};
use crate::test_support::shown::line_of;
use crate::{Plain, Serializer as _, THEME};

#[test]
fn config_text_shows_control_character() {
	let line = line_of(vec![key("a\nb"), source("c\x1b[31m")]);
	assert_eq!(Plain::new(&THEME).line(&line), "a\\nbc\\e[31m");
}
