use crate::shown_group::ShownGroup;
use crate::shown_span::ShownSpan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownText(Vec<ShownGroup>);

impl ShownText {
	pub(crate) fn child(span_list: Vec<ShownSpan>) -> Self {
		Self(vec![ShownGroup::untagged_list(span_list)])
	}

	pub(crate) fn group_list(&self) -> &[ShownGroup] {
		&self.0
	}

	pub(crate) fn into_group_list(self) -> Vec<ShownGroup> {
		self.0
	}

	pub(crate) const fn new(group_list: Vec<ShownGroup>) -> Self {
		Self(group_list)
	}

	pub(crate) fn plain<T>(text: T) -> Self
	where
		T: Into<String>,
	{
		Self(vec![ShownGroup::untagged(text.into())])
	}

	pub(crate) fn text(&self) -> String {
		self.0
			.iter()
			.flat_map(ShownGroup::span_list)
			.map(ShownSpan::text)
			.collect()
	}
}
