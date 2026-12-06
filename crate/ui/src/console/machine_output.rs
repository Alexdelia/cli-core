use std::io;

use super::Stdio;
use crate::event::Stream;

#[derive(Debug)]
pub struct MachineOutput<'stdio> {
	stdio: &'stdio mut Stdio,
}

impl<'stdio> MachineOutput<'stdio> {
	pub fn err(&mut self, text: &str) -> io::Result<()> {
		self.stdio.write(Stream::Stderr, text)
	}

	pub fn json(&mut self, value: &serde_json::Value) -> io::Result<()> {
		self.out(&format!("{value}\n"))
	}

	pub(crate) const fn new(stdio: &'stdio mut Stdio) -> Self {
		Self { stdio }
	}

	pub fn out(&mut self, text: &str) -> io::Result<()> {
		self.stdio.write(Stream::Stdout, text)
	}
}
