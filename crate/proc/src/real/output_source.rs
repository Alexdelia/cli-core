use std::io;
use std::os::fd::AsFd;

use tokio::io::{AsyncRead, AsyncReadExt as _};

pub(crate) trait OutputSource: AsFd {
	const TERMINAL: bool;

	async fn read_into(&mut self, buffer: &mut [u8]) -> io::Result<usize>;
}

impl<R: AsyncRead + AsFd + Unpin> OutputSource for R {
	const TERMINAL: bool = false;

	async fn read_into(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
		self.read(buffer).await
	}
}
