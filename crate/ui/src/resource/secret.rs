use std::fmt::{self, Debug, Formatter};

use serde::{Serialize, Serializer};

use super::visible_text::visible;
use crate::fragment::{Fragment, SECRET_PLACEHOLDER};
use crate::fragment_flag::FragmentFlag;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const VALUE: StyleKey = StyleKey::new("secret.value");

#[derive(Clone, PartialEq, Eq)]
pub struct Secret {
	value: String,
}

impl Secret {
	#[must_use]
	pub fn new(value: &str) -> Self {
		Self {
			value: value.to_owned(),
		}
	}
}

impl Debug for Secret {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		write!(f, "Secret({SECRET_PLACEHOLDER})")
	}
}

impl Leaf for Secret {
	const PATH: &'static str = "secret";

	fn flag(&self) -> FragmentFlag {
		FragmentFlag::Secret
	}

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(VALUE, visible(&self.value).into_owned())]
	}
}

impl Serialize for Secret {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		serializer.serialize_str(SECRET_PLACEHOLDER)
	}
}

#[must_use]
pub fn secret(value: &str) -> Fragment {
	Fragment::from(Secret::new(value))
}
