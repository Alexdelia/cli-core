use std::io;

use super::{Mode, Stdio};
use crate::event::Stream;
use crate::fragment::Fragment;
use crate::layout::{self, LineShape};

pub fn report_info(stdio: &mut Stdio, mode: Mode, fragment_list: &[Fragment]) -> io::Result<()> {
	let line = layout::info(fragment_list, LineShape::of(mode));
	let mut text = mode.serializer(Stream::Stdout).line(&line);
	text.push('\n');
	stdio.write(Stream::Stdout, &text)
}
