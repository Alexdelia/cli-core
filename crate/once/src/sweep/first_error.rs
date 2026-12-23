use std::io;

#[derive(Debug, Default)]
pub(super) struct FirstError {
	error: Option<io::Error>,
}

impl FirstError {
	pub(super) fn into_result(self) -> io::Result<()> {
		self.error.map_or(Ok(()), Err)
	}

	pub(super) fn success<T>(&mut self, result: io::Result<T>) -> Option<T> {
		result
			.map_err(|error| {
				let _: &mut io::Error = self.error.get_or_insert(error);
			})
			.ok()
	}
}
