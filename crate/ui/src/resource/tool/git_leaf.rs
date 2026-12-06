use serde::{Deserialize, Serialize};

use super::git::{BRANCH, COMMIT, DATE, SUBJECT};
use crate::leaf::Leaf;
use crate::resource::visible_text::visible;
use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GitBranch(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GitCommit(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GitDate(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GitSubject(pub String);

impl Leaf for GitBranch {
	const PATH: &'static str = "git.branch";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(BRANCH, visible(&self.0).into_owned())]
	}
}

impl Leaf for GitCommit {
	const PATH: &'static str = "git.commit";

	fn span_list(&self) -> Vec<Span> {
		vec![
			Span::Prefix { style: COMMIT },
			Span::text(COMMIT, visible(&self.0).into_owned()),
		]
	}
}

impl Leaf for GitDate {
	const PATH: &'static str = "git.date";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(DATE, visible(&self.0).into_owned())]
	}
}

impl Leaf for GitSubject {
	const PATH: &'static str = "git.subject";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(SUBJECT, visible(&self.0).into_owned())]
	}
}
