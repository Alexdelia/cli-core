use std::fmt::Debug;
use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd};

pub(crate) trait PromptDevice: Send + 'static {
	type Input: AsFd + AsRawFd + Debug + Read + Send + 'static;
	type Output: AsRawFd + Debug + Send + Write + 'static;

	fn input(&self) -> Self::Input;

	fn output(&self) -> Self::Output;
}
