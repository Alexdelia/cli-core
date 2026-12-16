use super::{LineShape, report_detail_content, report_detail_header, report_detail_location};
use crate::glyph::GlyphMode;
use crate::label;
use crate::resource;
use crate::test_support::shown::{ansi_line, plain_line};

#[test]
fn header_is_error_keyword_and_header_fragment() {
	let line = report_detail_header(
		&resource::label(label!("patient::create_test")),
		LineShape::Log,
	);
	assert_eq!(plain_line(&line), "error: patient::create_test");
	let colored = ansi_line(GlyphMode::Ascii, &line);
	assert!(colored.contains("error"), "{colored:?}");
}

#[test]
fn location_is_path_with_a_trailing_colon() {
	let line = report_detail_location("backend/test.rs:42:5", LineShape::Log);
	assert_eq!(plain_line(&line), "backend/test.rs:42:5:");
}

#[test]
fn content_joins_fragments_and_keeps_an_empty_line() {
	let fragments = vec![
		resource::label(label!("assertion")),
		resource::label(label!("failed")),
	];
	let line = report_detail_content(&fragments, LineShape::Log);
	assert_eq!(plain_line(&line), "assertion failed");
	assert_eq!(plain_line(&report_detail_content(&[], LineShape::Log)), "");
}
