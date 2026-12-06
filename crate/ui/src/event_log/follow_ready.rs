use std::io;
use std::path::Path;

use clock::Clock;

use super::follow_run::follow;
use super::render_error::RenderError;
use crate::console::{Mode, Stdio, StreamColor, Terminal};
use crate::core_theme::THEME;
use crate::event::ReadyEnd;
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::projection::{ReadySeen, ReadyWatch, mode_projection};

const QUIET: Mode = Mode {
	color: StreamColor {
		stderr: false,
		stdout: false,
	},
	glyph: GlyphMode::Ascii,
	live: false,
	markup: false,
	stderr_shape: LineShape::Log,
	theme: &THEME,
};

pub async fn follow_quietly_until_ready(
	dir: &Path,
	clock: &dyn Clock,
) -> Result<ReadyEnd, RenderError> {
	let mut stdio = Stdio::new(
		Box::new(io::sink()),
		Box::new(io::sink()),
		Terminal::default(),
	);
	follow_until_ready(dir, &mut stdio, QUIET, false, clock).await
}

pub async fn follow_until_ready(
	dir: &Path,
	stdio: &mut Stdio,
	mode: Mode,
	show_debug: bool,
	clock: &dyn Clock,
) -> Result<ReadyEnd, RenderError> {
	let seen = ReadySeen::default();
	let watch = ReadyWatch::new(mode_projection(mode, show_debug), seen.clone());
	let ready = seen.clone();
	follow(
		dir,
		stdio,
		vec![Box::new(watch)],
		clock,
		&|| false,
		&move || ready.is_ready(),
	)
	.await?;
	Ok(seen.end())
}
