use std::borrow::Cow;
use std::fmt::{self, Debug, Formatter};

use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;

use crate::fragment_flag::FragmentFlag;
use crate::leaf::Leaf;
use crate::span::Span;

pub(crate) const SECRET_PLACEHOLDER: &str = "<hidden>";

#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct Fragment {
	flag: FragmentFlag,
	path: Cow<'static, str>,
	span_list: Vec<Span>,
	value: Value,
}

#[derive(Serialize)]
struct StoredFragment<'fragment> {
	flag: FragmentFlag,
	path: &'fragment str,
	span_list: &'fragment [Span],
	value: &'fragment Value,
}

impl Fragment {
	#[must_use]
	pub const fn flag(&self) -> FragmentFlag {
		self.flag
	}

	pub(crate) fn into_span_list(self) -> Vec<Span> {
		self.span_list
	}

	#[must_use]
	pub fn of<L>(leaf: &L) -> Self
	where
		L: Leaf,
	{
		let flag = leaf.flag();
		let value = if flag == FragmentFlag::Secret {
			Value::String(SECRET_PLACEHOLDER.to_owned())
		} else {
			serde_json::to_value(leaf).unwrap_or_default()
		};
		Self {
			flag,
			path: Cow::Borrowed(L::PATH),
			span_list: leaf.span_list(),
			value,
		}
	}

	#[must_use]
	pub fn path(&self) -> &str {
		&self.path
	}

	#[must_use]
	pub fn redacted(&self) -> Self {
		if self.flag != FragmentFlag::Secret {
			return self.clone();
		}
		Self {
			flag: self.flag,
			path: self.path.clone(),
			span_list: self.span_list.iter().cloned().map(Span::redacted).collect(),
			value: Value::String(SECRET_PLACEHOLDER.to_owned()),
		}
	}

	#[must_use]
	pub fn span_list(&self) -> &[Span] {
		&self.span_list
	}

	#[must_use]
	pub const fn value(&self) -> &Value {
		&self.value
	}
}

impl Debug for Fragment {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		let shown = self.redacted();
		f.debug_struct("Fragment")
			.field("flag", &shown.flag)
			.field("path", &shown.path)
			.field("span_list", &shown.span_list)
			.field("value", &shown.value)
			.finish()
	}
}

impl<L> From<L> for Fragment
where
	L: Leaf,
{
	fn from(leaf: L) -> Self {
		Self::of(&leaf)
	}
}

impl Serialize for Fragment {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		let stored = self.redacted();
		StoredFragment {
			flag: stored.flag,
			path: &stored.path,
			span_list: &stored.span_list,
			value: &stored.value,
		}
		.serialize(serializer)
	}
}
