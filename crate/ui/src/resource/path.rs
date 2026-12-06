use std::path::Path;

use super::path_leaf::{PathFile, PathLog};
use crate::fragment::Fragment;
use crate::style_key::StyleKey;

pub const FILE: StyleKey = StyleKey::new("path.file");
pub const LOG: StyleKey = StyleKey::new("path.log");

#[must_use]
pub fn file(path: &Path) -> Fragment {
	Fragment::from(PathFile(path.to_string_lossy().into_owned()))
}

#[must_use]
pub fn log(path: &Path) -> Fragment {
	Fragment::from(PathLog(path.to_string_lossy().into_owned()))
}
