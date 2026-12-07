use std::fmt::Debug;

use tracing::field::{Field, Visit};

const MESSAGE: &str = "message";

#[derive(Default)]
pub(super) struct EventText {
	field_list: Vec<String>,
	message: Option<String>,
}

impl EventText {
	pub(super) fn into_string(self) -> String {
		self.message
			.into_iter()
			.chain(self.field_list)
			.collect::<Vec<_>>()
			.join(" ")
	}
}

impl Visit for EventText {
	fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
		if field.name() == MESSAGE {
			self.message = Some(format!("{value:?}"));
		} else {
			self.field_list.push(format!("{}={value:?}", field.name()));
		}
	}
}
