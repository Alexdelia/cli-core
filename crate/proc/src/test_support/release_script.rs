use ui::{Event, Label, Prose, Record, prose, resource};

pub(crate) fn error_list(record_list: &[Record]) -> Vec<Prose> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::Error(notice) = record.event.clone() {
				Some(notice.prose)
			} else {
				None
			}
		})
		.collect()
}

pub(crate) fn not_released(label: Label) -> Prose {
	prose!("{} not released", resource::label(label))
}
