use super::stdin_content::StdinContent;

#[test]
fn stdin_content_keeps_its_byte_list() {
	assert_eq!(
		StdinContent::new(b"a\0b".to_vec()).byte_list(),
		b"a\0b".as_slice()
	);
}

#[test]
fn stdin_content_debug_shows_its_byte_count_only() {
	assert_eq!(
		format!(
			"{content:?}",
			content = StdinContent::new(b"hunter2".to_vec())
		),
		"StdinContent { byte_count: 7, .. }"
	);
}
