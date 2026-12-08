use std::path::PathBuf;

use crate::Origin;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loaded<S> {
	pub config: S,
	pub file: Option<PathBuf>,
	pub origin: Vec<(&'static str, Origin)>,
}
