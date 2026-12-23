const CHARACTER_LIMIT: usize = 500;

#[derive(Clone, Copy, Debug)]
pub struct Notification<'text> {
	pub command: &'text str,
	pub target: Option<&'text str>,
}

impl Notification<'_> {
	pub(crate) fn shortened(&self) -> Self {
		Self {
			command: cut(self.command),
			target: self.target.map(cut),
		}
	}
}

fn cut(text: &str) -> &str {
	text.char_indices()
		.nth(CHARACTER_LIMIT)
		.map_or(text, |(end, _character)| text.split_at(end).0)
}
