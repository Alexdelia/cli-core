use std::io::{self, ErrorKind};

pub(super) const RETRY_COUNT: usize = 16;

pub(crate) fn retry_missing<T>(mut attempt: impl FnMut() -> io::Result<T>) -> io::Result<T> {
	for _ in 0..RETRY_COUNT {
		match attempt() {
			Err(error) if is_concurrent_removal(&error) => {}
			outcome => return outcome,
		}
	}
	attempt()
}

fn is_concurrent_removal(error: &io::Error) -> bool {
	matches!(error.kind(), ErrorKind::NotFound | ErrorKind::AlreadyExists)
}
