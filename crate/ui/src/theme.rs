use std::{iter, ptr};

use crate::style_key::StyleKey;
use crate::theme_entry::ThemeEntry;

#[macro_export]
macro_rules! theme {
	(@mark) => {
		$crate::Mark::none()
	};
	(@mark $mark:expr) => {
		$mark
	};
	(@entry $key:expr, $hue:expr, $weight:expr, $meaning:expr $(, $mark:expr)?) => {
		$crate::ThemeEntry {
			hue: $hue,
			key: $key,
			mark: $crate::theme!(@mark $($mark)?),
			meaning: $meaning,
			weight: $weight,
		}
	};
	($($(#[$attribute:meta])* ($key:expr, $hue:expr, $weight:expr, $meaning:expr $(, $mark:expr)? $(,)?)),* $(,)?) => {
		$crate::Theme {
			base: None,
			own_entry_list: &[$($(#[$attribute])* $crate::theme!(@entry $key, $hue, $weight, $meaning $(, $mark)?)),*],
		}
	};
	($base:path $(, $(#[$attribute:meta])* ($key:expr, $hue:expr, $weight:expr, $meaning:expr $(, $mark:expr)? $(,)?))* $(,)?) => {
		$crate::Theme {
			base: Some(&$base),
			own_entry_list: &[$($(#[$attribute])* $crate::theme!(@entry $key, $hue, $weight, $meaning $(, $mark)?)),*],
		}
	};
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
	pub base: Option<&'static Self>,
	pub own_entry_list: &'static [ThemeEntry],
}

impl Theme {
	fn base_entry(&self, key: &str) -> Option<&'static ThemeEntry> {
		self.base?.entry(key)
	}

	#[must_use]
	pub fn entry(&self, key: &str) -> Option<&'static ThemeEntry> {
		self.own_entry(key).or_else(|| self.base_entry(key))
	}

	#[must_use]
	pub fn entry_list(&self) -> Vec<&'static ThemeEntry> {
		let base_list = self.base.map_or_default(Self::entry_list);
		let unshadowed_list = base_list
			.into_iter()
			.filter(|entry| self.own_entry(entry.key.as_str()).is_none());
		self.own_entry_list.iter().chain(unshadowed_list).collect()
	}

	pub(crate) fn mark_column(&self, key: &StyleKey) -> usize {
		let entry_list = iter::successors(Some(self), |theme| theme.base)
			.flat_map(|theme| theme.own_entry_list)
			.filter(|entry| entry.key.group() == key.group())
			.filter(|entry| self.shows(entry));
		#[cfg(feature = "report")]
		let shown_entry_list = entry_list.filter(|entry| entry.meaning != crate::Meaning::Cached);
		#[cfg(not(feature = "report"))]
		let shown_entry_list = entry_list;
		shown_entry_list
			.filter_map(|entry| entry.mark.word)
			.map(str::len)
			.max()
			.unwrap_or(0)
	}

	fn own_entry(&self, key: &str) -> Option<&'static ThemeEntry> {
		self.own_entry_list
			.iter()
			.find(|entry| entry.key.as_str() == key)
	}

	fn shows(&self, entry: &ThemeEntry) -> bool {
		self.entry(entry.key.as_str())
			.is_some_and(|shown| ptr::eq(shown, entry))
	}
}
