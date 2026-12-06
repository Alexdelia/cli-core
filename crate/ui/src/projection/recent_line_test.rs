use super::recent_line::{RecentLine, TAIL_BYTE_LIMIT, TAIL_LINE_LIMIT, byte_count, last_mebibyte};
use crate::core_theme::THEME;
use crate::event::{ChildLine, TransformId};
use crate::glyph::GlyphMode;
use crate::serializer::{Ansi, Serializer as _};
use crate::sgr::ChildStyle;
use crate::shown_group::ShownGroup;
use crate::shown_span::ShownSpan;
use crate::shown_text::ShownText;
use crate::styled_line::StyledLine;
use crate::test_support::shown::{plain_line, plain_list};
use crate::transform;

const HUGE_LINE_BYTE_COUNT: usize = 10 * 1024 * 1024;
const PIECE_BYTE_COUNT: usize = 600 * 1024;

fn plain(text: &str) -> ShownText {
	ShownText::plain(text)
}

fn text_list(ring: &RecentLine, total: u64) -> Vec<String> {
	plain_list(&ring.failure_tail(total).into_line_list())
}

#[test]
fn ring_keeps_the_last_500_line_window() {
	let mut ring = RecentLine::new();
	for index in 1_u32..=600 {
		ring.push(plain(&format!("line {index}")));
	}
	let tail = ring.failure_tail(600);
	let expected: Vec<String> = (101_u32..=600)
		.map(|index| format!("line {index}"))
		.collect();
	assert_eq!(text_list(&ring, 600), expected);
	assert_eq!((tail.shown(), tail.total()), (500, 600));
	assert_eq!(tail.into_line_list().len(), TAIL_LINE_LIMIT);
}

#[test]
fn ring_last_takes_the_newest_line_window() {
	let mut ring = RecentLine::new();
	for text in ["a", "b", "c"] {
		ring.push(plain(text));
	}
	let last: Vec<String> = ring.last(2).into_iter().map(plain_line).collect();
	assert_eq!(last, ["b", "c"]);
	assert_eq!(ring.last(9).len(), 3);
	assert_eq!(ring.last(0), Vec::<&StyledLine>::new());
}

#[test]
fn ring_byte_cap_drops_the_oldest_line() {
	let mut ring = RecentLine::new();
	for letter in ["a", "b", "c"] {
		ring.push(plain(&letter.repeat(PIECE_BYTE_COUNT)));
	}
	assert_eq!(text_list(&ring, 3), ["c".repeat(PIECE_BYTE_COUNT)]);
	assert_eq!(ring.failure_tail(3).shown(), 1);
}

#[test]
fn ring_cuts_a_huge_line_to_its_last_mebibyte() {
	let encoded_char = "\u{20ac}";
	let tail_length = TAIL_BYTE_LIMIT - 2;
	let head_length = HUGE_LINE_BYTE_COUNT - tail_length - encoded_char.len();
	let kept = format!("{}end", "y".repeat(tail_length - 3));
	let text = format!("{}{encoded_char}{kept}", "y".repeat(head_length));
	let mut ring = RecentLine::new();
	ring.push(plain("before"));
	ring.push(plain(&text));
	let kept_list = text_list(&ring, 2);
	assert_eq!(kept_list.len(), 1);
	assert_eq!(kept_list[0].len(), 0x000F_FFFE);
	assert!(kept_list[0].ends_with("end"));
	assert_eq!(kept_list[0], kept);
}

#[test]
fn ring_cut_line_frees_its_memory() {
	let span_list = vec![ShownSpan::new(None, "y".repeat(HUGE_LINE_BYTE_COUNT))];
	let kept_list = last_mebibyte(span_list, HUGE_LINE_BYTE_COUNT);
	assert_eq!(byte_count(&kept_list), TAIL_BYTE_LIMIT);
	let capacity: usize = kept_list
		.into_iter()
		.map(|span| span.into_text().capacity())
		.sum();
	assert!(capacity <= TAIL_BYTE_LIMIT, "{capacity}");
}

#[test]
fn ring_cut_drops_whole_leading_span_and_keeps_style() {
	let text = format!(
		"{}\x1b[31m{}\x1b[0m!",
		"x".repeat(HUGE_LINE_BYTE_COUNT),
		"r".repeat(TAIL_BYTE_LIMIT - 1)
	);
	let child = transform::apply(
		&[TransformId::Default],
		&ChildLine::new(text.as_bytes()),
		ChildStyle::default(),
	)
	.into_line()
	.unwrap();
	let mut ring = RecentLine::new();
	ring.push(child);
	let line = ring.failure_tail(1).into_line_list().remove(0);
	assert_eq!(
		Ansi::new(&THEME, GlyphMode::Ascii, true).line(&line),
		format!("\x1b[31m{}\x1b[0m!", "r".repeat(TAIL_BYTE_LIMIT - 1))
	);
}

#[test]
fn ring_sizes_every_group() {
	let text = ShownText::new(vec![
		ShownGroup::untagged("a".repeat(TAIL_BYTE_LIMIT)),
		ShownGroup::untagged(" ".to_owned()),
	]);
	let mut ring = RecentLine::new();
	ring.push(text);
	assert_eq!(
		text_list(&ring, 1),
		[format!("{} ", "a".repeat(TAIL_BYTE_LIMIT - 1))]
	);
}
