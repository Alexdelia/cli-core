use crate::Mark;

#[test]
fn mark_none_has_no_glyph() {
	assert_eq!(
		Mark::none(),
		Mark {
			nerd: None,
			word: None,
		}
	);
}
