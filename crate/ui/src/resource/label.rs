use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use super::label_error::LabelError;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

#[macro_export]
macro_rules! label {
	($text:literal) => {{
		const LABEL: $crate::Label = $crate::Label::from_static($text);
		LABEL
	}};
}

pub const NAME: StyleKey = StyleKey::new("label.name");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Label(Cow<'static, str>);

impl Label {
	#[must_use]
	pub fn as_str(&self) -> &str {
		&self.0
	}

	#[doc(hidden)]
	#[must_use]
	pub const fn from_static(text: &'static str) -> Self {
		assert!(
			is_identifier(text),
			"label must match [a-z0-9][a-z0-9._:-]*"
		);
		Self(Cow::Borrowed(text))
	}

	pub fn parse(text: &str) -> Result<Self, LabelError> {
		if is_identifier(text) {
			Ok(Self(Cow::Owned(text.to_owned())))
		} else {
			Err(LabelError {
				rejected: text.to_owned(),
			})
		}
	}
}

impl Leaf for Label {
	const PATH: &'static str = "label";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(NAME, self.as_str())]
	}
}

impl TryFrom<String> for Label {
	type Error = LabelError;

	fn try_from(text: String) -> Result<Self, Self::Error> {
		Self::parse(&text)
	}
}

impl From<Label> for String {
	fn from(label: Label) -> Self {
		label.0.into_owned()
	}
}

#[must_use]
pub fn label(label: Label) -> Fragment {
	Fragment::from(label)
}

const fn is_identifier(text: &str) -> bool {
	let Some((&head, mut rest)) = text.as_bytes().split_first() else {
		return false;
	};
	if !is_head(head) {
		return false;
	}
	while let Some((&current, tail)) = rest.split_first() {
		if !is_tail(current) {
			return false;
		}
		rest = tail;
	}
	true
}

const fn is_head(byte: u8) -> bool {
	byte.is_ascii_lowercase() || byte.is_ascii_digit()
}

const fn is_tail(byte: u8) -> bool {
	is_head(byte) || matches!(byte, b'.' | b'_' | b':' | b'-')
}
