use std::path::{Path, PathBuf};

use super::render_error::RenderError;
use super::run_render::RunRender;
use crate::console::{Mode, Stdio};
use crate::event::ReadyEnd;
use crate::projection::{ReadySeen, ReadyWatch, mode_projection};
use crate::run_dir::is_live;

pub(super) type Step = fn(&mut RunRender, &mut Stdio) -> Result<(), RenderError>;

#[derive(Debug)]
struct Followed {
	dir: PathBuf,
	render: RunRender,
	seen: ReadySeen,
}

#[derive(Debug)]
pub(super) struct ReadySlot {
	end: Option<Result<ReadyEnd, RenderError>>,
	followed: Option<Box<Followed>>,
}

impl ReadySlot {
	pub(super) fn drained(&mut self, stdio: &mut Stdio) {
		self.stepped(stdio, fit_terminal);
		self.stepped(stdio, drain_all);
	}

	pub(super) fn end(self) -> Option<Result<ReadyEnd, RenderError>> {
		self.end
	}

	pub(super) const fn is_following(&self) -> bool {
		self.followed.is_some()
	}

	pub(super) fn is_released_now(&self) -> bool {
		self.followed.as_ref().is_some_and(|followed| {
			followed.seen.is_ready() || !matches!(is_live(&followed.dir), Ok(true))
		})
	}

	pub(super) fn open(dir: &Path, mode: Mode, show_debug: bool) -> Self {
		let seen = ReadySeen::default();
		let watch = ReadyWatch::new(mode_projection(mode, show_debug), seen.clone());
		match RunRender::open(dir, vec![Box::new(watch)]) {
			Ok(render) => Self {
				end: None,
				followed: Some(Box::new(Followed {
					dir: dir.to_path_buf(),
					render,
					seen,
				})),
			},
			Err(error) => Self {
				end: Some(Err(error)),
				followed: None,
			},
		}
	}

	pub(super) fn settled(&mut self, stdio: &mut Stdio, released_now: bool) {
		if let Some(mut followed) = self
			.followed
			.take_if(|followed| released_now || followed.render.is_ended())
		{
			let settled = followed
				.render
				.erase_live(stdio)
				.and_then(|()| followed.render.finish())
				.map(|()| followed.seen.end());
			self.end = Some(settled);
		}
	}

	pub(super) fn stepped(&mut self, stdio: &mut Stdio, step: Step) {
		if let Some(mut followed) = self.followed.take() {
			match step(&mut followed.render, stdio) {
				Ok(()) => self.followed = Some(followed),
				Err(error) => {
					let _erased = followed.render.erase_live(stdio);
					self.end = Some(Err(error));
				}
			}
		}
	}
}

fn drain_all(render: &mut RunRender, stdio: &mut Stdio) -> Result<(), RenderError> {
	render.drain(stdio, &|| false).map(drop)
}

fn fit_terminal(render: &mut RunRender, stdio: &mut Stdio) -> Result<(), RenderError> {
	let size = stdio.size();
	render.resize(stdio, size)
}

pub(super) fn hold_live(render: &mut RunRender, stdio: &mut Stdio) -> Result<(), RenderError> {
	render.hold_live(stdio)
}

pub(super) fn release_live(render: &mut RunRender, stdio: &mut Stdio) -> Result<(), RenderError> {
	render.release_live(stdio)
}
