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

#[test]
fn mark_new_has_both_glyph() {
	assert_eq!(
		Mark::new("\u{f058}", "OK"),
		Mark {
			nerd: Some("\u{f058}"),
			word: Some("OK"),
		}
	);
}

#[test]
fn mark_prefix_has_only_a_nerd_glyph() {
	assert_eq!(
		Mark::prefix("\u{f057}"),
		Mark {
			nerd: Some("\u{f057}"),
			word: None,
		}
	);
}
