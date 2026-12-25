use std::ffi::OsString;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::env_override::EnvOverride;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invocation {
	pub argv: Vec<String>,
	pub cwd: String,
	pub env: Vec<EnvOverride>,
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub env_cleared: bool,
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub env_removed: Vec<String>,
}

impl Invocation {
	#[must_use]
	pub fn from_os(argv: &[OsString], cwd: &Path, env: Vec<EnvOverride>) -> Self {
		Self {
			argv: argv
				.iter()
				.map(|argument| argument.to_string_lossy().into_owned())
				.collect(),
			cwd: cwd.to_string_lossy().into_owned(),
			env,
			env_cleared: false,
			env_removed: Vec::new(),
		}
	}
}
