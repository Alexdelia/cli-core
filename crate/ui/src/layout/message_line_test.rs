use std::path::Path;

use super::{LineShape, confirm_prompt, info, question};
use crate::resource::{self, path};
use crate::test_support::shown::{markup_line, plain_line};
use crate::{Fragment, label};

fn message() -> Vec<Fragment> {
	vec![
		resource::label(label!("docker")),
		resource::count(1, 2),
		path::file(Path::new("/x")),
	]
}

#[test]
fn terminal_info_lists_each_resource() {
	assert_eq!(
		plain_line(&info(&message(), LineShape::Terminal)),
		"INFO docker 1/2 /x"
	);
	assert_eq!(plain_line(&info(&[], LineShape::Terminal)), "INFO");
}

#[test]
fn log_info_has_the_keyword() {
	assert_eq!(
		plain_line(&info(&message(), LineShape::Log)),
		"info: docker 1/2 /x"
	);
	assert_eq!(
		markup_line(&info(&message()[..1], LineShape::Log)),
		"{keyword}info{/}: {label}docker{/}"
	);
}

#[test]
fn question_spaces_each_resource_without_glyph() {
	let line = question(&[resource::label(label!("clean")), resource::count(1, 2)]);
	assert_eq!(plain_line(&line), "clean 1/2");
	assert_eq!(plain_line(&question(&[])), "");
}

#[test]
fn confirm_prompt_ends_with_the_key_and_a_space() {
	let question = [resource::label(label!("clean")), resource::size(1536)];
	assert_eq!(
		plain_line(&confirm_prompt(&question)),
		"clean 1.5KiB [y/N] "
	);
	assert_eq!(
		markup_line(&confirm_prompt(&question)),
		"{label}clean{/} {size}1.5KiB{/} {prompt}[y/N]{/} "
	);
	assert_eq!(plain_line(&confirm_prompt(&[])), "[y/N] ");
}
