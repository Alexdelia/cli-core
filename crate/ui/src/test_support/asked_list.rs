use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::core_theme::THEME;
use crate::fragment::Fragment;
use crate::piece::Piece;
use crate::serializer::{Plain, Serializer as _};
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[derive(Clone, Debug, Default)]
pub struct AskedList(Arc<Mutex<Vec<Vec<Fragment>>>>);

impl AskedList {
	fn asked(&self) -> MutexGuard<'_, Vec<Vec<Fragment>>> {
		self.0.lock().unwrap_or_else(PoisonError::into_inner)
	}

	#[must_use]
	pub fn fragment_list(&self) -> Vec<Vec<Fragment>> {
		self.asked().clone()
	}

	#[must_use]
	pub fn plain_list(&self) -> Vec<Vec<String>> {
		self.asked()
			.iter()
			.map(|fragment_list| fragment_list.iter().map(plain).collect())
			.collect()
	}

	pub(crate) fn push(&self, fragment_list: &[Fragment]) {
		self.asked().push(fragment_list.to_vec());
	}
}

fn plain(fragment: &Fragment) -> String {
	Plain::new(&THEME).line(&StyledLine {
		piece_list: vec![Piece::Fragment(fragment.clone())],
		tone: Tone::Normal,
	})
}
