use super::pick_list::PickList;
use crate::THEME;
use crate::glyph::GlyphMode;
use crate::resource::tool::git;
use crate::test_support::shown::plain_line;

fn pick_list(col_count: usize) -> PickList {
	let item_list = ["DM-123-a", "DM-123-b", "develop"].map(git::branch);
	PickList::new(&item_list, &THEME, GlyphMode::Ascii, col_count)
}

#[test]
fn key_is_the_visible_text_cut_to_col_count_minus_the_pointer() {
	assert_eq!(
		pick_list(80).key_list(),
		["DM-123-a", "DM-123-b", "develop"]
	);
	assert_eq!(
		pick_list(9).key_list(),
		["DM-123\u{1}", "DM-123\u{2}", "develop"]
	);
}

#[test]
fn each_key_draws_its_own_row() {
	let pick_list = pick_list(9);
	let line = pick_list.line("DM-123\u{2}", true, &[]).unwrap();
	assert_eq!(plain_line(&line), "> DM-123-");
	assert!(pick_list.line("unknown", true, &[]).is_none());
	let none: &[String] = &[];
	assert_eq!(PickList::default().key_list(), none);
}
