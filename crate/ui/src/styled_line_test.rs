use crate::test_support::demo_leaf::{DemoLeaf, DemoSecret};
use crate::test_support::demo_theme::DEMO_BASE;
use crate::{Joint, Piece, Plain, Serializer as _, StyledLine, Tone, prose};

#[test]
fn redacted_line_hides_every_secret_and_keeps_the_rest() {
	let line = StyledLine {
		piece_list: vec![
			Piece::Fragment(DemoSecret::new("s1").into()),
			Piece::Joint(Joint::Space),
			Piece::Prose(prose!(
				"{} has {}",
				DemoLeaf::new("key"),
				DemoSecret::new("s2")
			)),
		],
		tone: Tone::Pending,
	};
	let plain = Plain::new(&DEMO_BASE);
	assert_eq!(plain.line(&line), "s1 key has s2");
	let redacted = line.redacted();
	assert_eq!(plain.line(&redacted), "<hidden> key has <hidden>");
	assert_eq!(redacted.tone, Tone::Pending);
}
