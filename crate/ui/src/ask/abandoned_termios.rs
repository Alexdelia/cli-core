use std::os::fd::AsFd;

use super::AskError;
use super::saved_termios::SavedTermios;

pub(crate) struct AbandonedTermios<F: AsFd>(Option<SavedTermios<F>>);

impl<F: AsFd> AbandonedTermios<F> {
	pub(crate) fn keep_if_interrupted<T>(
		&mut self,
		saved: SavedTermios<F>,
		answer: &Result<T, AskError>,
	) {
		if matches!(*answer, Err(AskError::Interrupted)) {
			let _kept = self.0.get_or_insert(saved);
		}
	}

	pub(crate) const fn new() -> Self {
		Self(None)
	}
}

impl<F: AsFd> Drop for AbandonedTermios<F> {
	fn drop(&mut self) {
		if let Some(saved) = self.0.as_ref() {
			saved.restore();
		}
	}
}
