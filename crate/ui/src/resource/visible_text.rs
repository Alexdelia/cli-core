use std::borrow::Cow;

use crate::visible_char::{is_escaped, push_visible};

pub(crate) fn visible(text: &str) -> Cow<'_, str> {
	if !text.chars().any(is_escaped) {
		return Cow::Borrowed(text);
	}
	let mut escaped = String::with_capacity(text.len());
	for character in text.chars() {
		push_visible(&mut escaped, character);
	}
	Cow::Owned(escaped)
}
