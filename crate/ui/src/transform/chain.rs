use super::default_chain;
use super::transformed::Transformed;
use crate::event::{ChildLine, TransformId};
use crate::sgr::ChildStyle;
use crate::shown_text::ShownText;

pub(crate) fn apply(chain: &[TransformId], line: &ChildLine, start: ChildStyle) -> Transformed {
	let lossy = ShownText::plain(String::from_utf8_lossy(line.as_bytes()));
	let (text, end) = chain
		.iter()
		.fold((Some(lossy), start), |(text, style), &id| {
			text.map_or((None, style), |shown| run(id, &shown, style))
		});
	Transformed::new(end, text)
}

fn run(id: TransformId, text: &ShownText, start: ChildStyle) -> (Option<ShownText>, ChildStyle) {
	match id {
		TransformId::Default => default_chain::run(text, start),
	}
}
