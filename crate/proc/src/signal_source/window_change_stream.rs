use crate::runner::LocalFuture;

pub trait WindowChangeStream {
	fn next(&mut self) -> LocalFuture<'_, Option<()>>;
}
