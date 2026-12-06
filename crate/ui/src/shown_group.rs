use crate::shown_span::ShownSpan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ShownGroup {
	path: Option<String>,
	span_list: Vec<ShownSpan>,
}

impl ShownGroup {
	pub(crate) fn into_span_list(self) -> Vec<ShownSpan> {
		self.span_list
	}

	pub(crate) fn path(&self) -> Option<&str> {
		self.path.as_deref()
	}

	pub(crate) fn span_list(&self) -> &[ShownSpan] {
		&self.span_list
	}

	pub(crate) const fn tagged(path: String, span_list: Vec<ShownSpan>) -> Self {
		Self {
			path: Some(path),
			span_list,
		}
	}

	pub(crate) fn untagged(text: String) -> Self {
		Self::untagged_list(vec![ShownSpan::new(None, text)])
	}

	pub(crate) const fn untagged_list(span_list: Vec<ShownSpan>) -> Self {
		Self {
			path: None,
			span_list,
		}
	}

	pub(crate) fn with_span_list(&self, span_list: Vec<ShownSpan>) -> Self {
		Self {
			path: self.path.clone(),
			span_list,
		}
	}
}
