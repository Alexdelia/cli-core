use std::path::Path;

use super::{LineShape, error, warn};
use crate::event::Notice;
use crate::glyph::GlyphMode;
use crate::resource::{self, path};
use crate::test_support::shown::{ansi_line, markup_line, plain_line};
use crate::{StyledLine, label, prose};

fn plain(line_list: &[StyledLine]) -> Vec<String> {
	line_list.iter().map(plain_line).collect()
}

fn helped() -> Notice {
	Notice {
		help: Some(prose!("install it")),
		prose: prose!("no {}", resource::label(label!("docker"))),
	}
}

#[test]
fn warn_and_error_carry_their_word() {
	let notice = Notice::from(prose!("no {}", resource::label(label!("docker"))));
	for shape in [LineShape::Log, LineShape::Terminal] {
		assert_eq!(plain(&warn(&notice, shape)), ["warning: no docker"]);
		assert_eq!(plain(&error(&notice, shape)), ["error: no docker"]);
	}
}

#[test]
fn log_help_is_its_own_line() {
	assert_eq!(
		plain(&error(&helped(), LineShape::Log)),
		["error: no docker", "help: install it"]
	);
	assert_eq!(
		plain(&warn(&helped(), LineShape::Log)),
		["warning: no docker", "help: install it"]
	);
}

#[test]
fn terminal_help_line_is_indented_with_a_cyan_keyword() {
	let line_list = error(&helped(), LineShape::Terminal);
	assert_eq!(
		plain(&line_list),
		["error: no docker", "  help: install it"]
	);
	assert_eq!(
		ansi_line(GlyphMode::Ascii, &line_list[1]),
		"  \x1b[36m\x1b[1mhelp\x1b[0m: install it"
	);
}

#[test]
fn error_line_terminal() {
	let notice = Notice::from(prose!("broken"));
	let line_list = error(&notice, LineShape::Terminal);
	assert_eq!(plain(&line_list), ["error: broken"]);
	assert_eq!(
		ansi_line(GlyphMode::Nerd, &line_list[0]),
		"\x1b[31m\x1b[1m\u{f057} error\x1b[0m: broken"
	);
}

#[test]
fn terminal_help_keeps_its_resource_color() {
	let notice = Notice {
		help: Some(prose!(
			"{} searches",
			resource::hinted_command(&["--any-worktree"])
		)),
		prose: prose!("broken"),
	};
	let line_list = error(&notice, LineShape::Terminal);
	assert_eq!(
		ansi_line(GlyphMode::Ascii, &line_list[1]),
		"  \x1b[36m\x1b[1mhelp\x1b[0m: \x1b[1m--any-worktree\x1b[0m searches"
	);
}

#[test]
fn markup_tags_the_keyword_and_each_resource() {
	let notice = Notice {
		help: Some(prose!("check {}", path::file(Path::new("/y")))),
		prose: prose!("cannot read {}", path::file(Path::new("/x"))),
	};
	let line_list = error(&notice, LineShape::Log);
	assert_eq!(
		markup_line(&line_list[0]),
		"{keyword}error{/}: cannot read {path.file}/x{/}"
	);
	assert_eq!(
		markup_line(&line_list[1]),
		"{keyword}help{/}: check {path.file}/y{/}"
	);
}
