use super::standing::Standing;
use crate::event::{Event, Notice};
use crate::fragment::Fragment;

#[derive(Clone, Debug, Default)]
pub(super) struct DiagnosticHold {
	diagnostic_list: Vec<(Standing, Notice)>,
	info_list: Vec<Vec<Fragment>>,
}

enum Held {
	Diagnostic(Standing, Notice),
	Info(Vec<Fragment>),
}

impl DiagnosticHold {
	pub(super) const fn has_diagnostic(&self) -> bool {
		!self.diagnostic_list.is_empty()
	}

	fn held(&self, event: &Event) -> Option<Held> {
		if !matches!(*event, Event::Error(_) | Event::Warn(_) | Event::Info(_)) {
			return None;
		}
		let owned = event.clone();
		if let Event::Info(fragment_list) = owned {
			return self.has_diagnostic().then_some(Held::Info(fragment_list));
		}
		if let Event::Error(notice) | Event::Warn(notice) = owned
			&& let Some(found) = standing(&notice)
		{
			return Some(Held::Diagnostic(found, notice));
		}
		None
	}

	pub(super) fn holds(&self, event: &Event) -> bool {
		self.held(event).is_some()
	}

	pub(super) fn info_list(&self) -> &[Vec<Fragment>] {
		&self.info_list
	}

	pub(super) fn keep(&mut self, event: &Event) {
		match self.held(event) {
			Some(Held::Diagnostic(standing, notice)) => {
				self.diagnostic_list.push((standing, notice));
			}
			Some(Held::Info(fragment_list)) => self.info_list.push(fragment_list),
			None => {}
		}
	}

	pub(super) fn notice_list(&self, standing: Standing) -> Vec<&Notice> {
		self.diagnostic_list
			.iter()
			.filter(|entry| entry.0 == standing)
			.map(|entry| &entry.1)
			.collect()
	}
}

fn standing(notice: &Notice) -> Option<Standing> {
	notice.prose.flag_list().find_map(Standing::of)
}
