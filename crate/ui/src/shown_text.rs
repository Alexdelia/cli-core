use crate::shown_group::ShownGroup;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownText(Vec<ShownGroup>);

impl ShownText {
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
}
