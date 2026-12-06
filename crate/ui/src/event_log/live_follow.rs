use super::drained::Drained;
use super::render_error::RenderError;
use super::run_render::RunRender;
use crate::console::Stdio;

#[derive(Debug)]
pub(super) struct LiveFollow<'stdio> {
	run: RunRender,
	settled: bool,
	stdio: &'stdio mut Stdio,
}

impl<'stdio> LiveFollow<'stdio> {
	pub(super) fn drain_chunk(&mut self) -> Result<Drained, RenderError> {
		self.run.drain_chunk(self.stdio)
	}

	pub(super) fn fit_terminal(&mut self) -> Result<(), RenderError> {
		let size = self.stdio.size();
		self.run.resize(self.stdio, size)
	}

	pub(super) const fn is_ended(&self) -> bool {
		self.run.is_ended()
	}

	pub(super) const fn new(run: RunRender, stdio: &'stdio mut Stdio) -> Self {
		Self {
			run,
			settled: false,
			stdio,
		}
	}

	pub(super) fn settle(mut self) -> Result<(), RenderError> {
		self.settled = true;
		self.run.erase_live(self.stdio)?;
		self.run.finish()
	}
}

impl Drop for LiveFollow<'_> {
	fn drop(&mut self) {
		if !self.settled {
			let _erased = self.run.erase_live(self.stdio);
		}
	}
}
