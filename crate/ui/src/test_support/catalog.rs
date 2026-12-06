use std::iter;

use crate::{Ansi, Fragment, GlyphMode, Markup, Piece, Plain, Serializer, StyledLine, Theme, Tone};

#[must_use]
pub fn catalog(theme: &'static Theme, sample_list: &[(&str, Fragment)]) -> String {
	let mode_list: [(&str, &dyn Serializer); 4] = [
		("nerd ansi ", &Ansi::new(theme, GlyphMode::Nerd, true)),
		("ascii ansi", &Ansi::new(theme, GlyphMode::Ascii, true)),
		("plain     ", &Plain::new(theme)),
		("markup    ", &Markup::new(theme)),
	];
	sample_list
		.iter()
		.map(|sample| sample_block(sample.0, &sample.1, &mode_list))
		.collect()
}

fn sample_block(name: &str, fragment: &Fragment, mode_list: &[(&str, &dyn Serializer)]) -> String {
	let line = StyledLine {
		piece_list: vec![Piece::Fragment(fragment.clone())],
		tone: Tone::Normal,
	};
	let mode_line_list = mode_list.iter().map(|&(mode, serializer)| {
		format!("  {mode}  |{}|\n", serializer.line(&line).escape_default())
	});
	iter::once(format!("{name}\n"))
		.chain(mode_line_list)
		.collect()
}
