use super::git_leaf::{GitBranch, GitCommit, GitDate, GitSubject};
use crate::fragment::Fragment;
use crate::style_key::StyleKey;

pub const BRANCH: StyleKey = StyleKey::new("git.branch");
pub const COMMIT: StyleKey = StyleKey::new("git.commit");
pub const DATE: StyleKey = StyleKey::new("git.date");
pub const SUBJECT: StyleKey = StyleKey::new("git.subject");

#[must_use]
pub fn commit(sha: &str) -> Fragment {
	Fragment::from(GitCommit(sha.to_owned()))
}

#[must_use]
pub fn branch(name: &str) -> Fragment {
	Fragment::from(GitBranch(name.to_owned()))
}

#[must_use]
pub fn subject(text: &str) -> Fragment {
	Fragment::from(GitSubject(text.to_owned()))
}

#[must_use]
pub fn date(text: &str) -> Fragment {
	Fragment::from(GitDate(text.to_owned()))
}
