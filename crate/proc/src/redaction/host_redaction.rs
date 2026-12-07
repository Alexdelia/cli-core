use std::cmp::Reverse;
use std::fs;
use std::path::PathBuf;

use super::path_prefix::PathPrefix;

const LOG: &str = "<log>";
const HOME: &str = "~";

#[derive(Debug)]
pub struct Redaction {
	prefix_list: Vec<PathPrefix>,
}

impl Redaction {
	#[must_use]
	pub fn byte_slice(&self, byte_list: &[u8]) -> Vec<u8> {
		self.prefix_list
			.iter()
			.fold(byte_list.to_vec(), |redacted, prefix| {
				prefix.replace(&redacted)
			})
	}

	#[must_use]
	pub fn new(home: Option<PathBuf>, log_root: Option<PathBuf>) -> Self {
		let prefix_list = [(log_root, LOG), (home, HOME)]
			.into_iter()
			.flat_map(|(path, replacement)| prefix_group(path, replacement))
			.collect();
		Self { prefix_list }
	}

	#[cfg(test)]
	#[must_use]
	pub(super) const fn prefix_count(&self) -> usize {
		self.prefix_list.len()
	}

	#[must_use]
	pub fn text(&self, text: &str) -> String {
		String::from_utf8_lossy(&self.byte_slice(text.as_bytes())).into_owned()
	}
}

fn prefix_group(root: Option<PathBuf>, replacement: &'static str) -> Vec<PathPrefix> {
	let mut group: Vec<PathPrefix> = root
		.into_iter()
		.flat_map(|given| {
			let canonical = fs::canonicalize(&given).ok();
			[Some(given), canonical]
		})
		.flatten()
		.filter_map(|form| PathPrefix::new(&form, replacement))
		.collect();
	group.sort_by_key(|prefix| Reverse(prefix.prefix_len()));
	group.dedup();
	group
}
