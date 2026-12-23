use std::io::{self, ErrorKind};

pub(crate) fn absent_as_none<T>(result: io::Result<T>) -> io::Result<Option<T>> {
	match result {
		Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
			Ok(None)
		}
		other => other.map(Some),
	}
}
