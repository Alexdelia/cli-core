use crate::event::{Event, Notice, Record};
use crate::{Fragment, Prose};

pub(crate) fn redacted_record(record: &Record) -> Record {
	Record {
		event: redacted_event(record.event.clone()),
		..record.clone()
	}
}

fn redacted_event(event: Event) -> Event {
	if let Event::Info(fragment_list) = event {
		Event::Info(fragment_list.iter().map(Fragment::redacted).collect())
	} else if let Event::TaskFact { fact } = event {
		Event::TaskFact {
			fact: fact.redacted(),
		}
	} else if let Event::Warn(notice) = event {
		Event::Warn(redacted_notice(&notice))
	} else if let Event::Error(notice) = event {
		Event::Error(redacted_notice(&notice))
	} else {
		event
	}
}

fn redacted_notice(notice: &Notice) -> Notice {
	Notice {
		help: notice.help.as_ref().map(Prose::redacted),
		prose: notice.prose.redacted(),
	}
}
