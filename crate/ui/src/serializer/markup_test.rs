use crate::test_support::demo_leaf::{DemoLeaf, DemoState};
use crate::test_support::demo_theme::DEMO_BASE;
use crate::{Joint, Markup, Piece, Serializer as _, StyledLine, Tone, prose};

fn markup(piece_list: Vec<Piece>) -> String {
	Markup::new(&DEMO_BASE).line(&StyledLine {
		piece_list,
		tone: Tone::Normal,
	})
}

#[test]
fn markup_tag_is_the_leaf_path() {
	assert_eq!(
		markup(vec![
			Piece::Fragment(DemoState::Ok.into()),
			Piece::Joint(Joint::Space),
			Piece::Fragment(DemoLeaf::new("x").into()),
		]),
		"{demo_state}OK{/} {demo}x{/}"
	);
}

#[test]
fn markup_tags_per_resource() {
	assert_eq!(
		markup(vec![
			Piece::Fragment(DemoState::Ok.into()),
			Piece::Joint(Joint::Space),
			Piece::Fragment(DemoLeaf::new("git").into()),
			Piece::Joint(Joint::Tab),
			Piece::Fragment(DemoState::Ready.into()),
		]),
		"{demo_state}OK{/} {demo}git{/}\t{demo_state}READY{/}"
	);
}

#[test]
fn markup_tags_each_adjacent_instance() {
	assert_eq!(
		markup(vec![
			Piece::Fragment(DemoLeaf::new("a").into()),
			Piece::Fragment(DemoLeaf::new("b").into()),
		]),
		"{demo}a{/}{demo}b{/}"
	);
}

#[test]
fn markup_escapes_brace() {
	assert_eq!(
		markup(vec![Piece::Prose(prose!("fn x() {{}}"))]),
		"fn x() {{}}"
	);
}

#[test]
fn markup_escapes_brace_inside_tag() {
	assert_eq!(
		markup(vec![Piece::Fragment(DemoLeaf::new("/a{b}").into())]),
		"{demo}/a{{b}}{/}"
	);
}
