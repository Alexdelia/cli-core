use std::collections::BTreeMap;

use crate::{Graph, NotRunReason, TaskEnd, TaskId};

pub(crate) fn settle_unstarted(graph: &Graph, end_map: &mut BTreeMap<TaskId, TaskEnd>) {
	for spec in graph.spec_list() {
		if !end_map.contains_key(&spec.id) {
			let reason = spec
				.need_list
				.iter()
				.filter_map(|need| end_map.get_key_value(need))
				.find_map(|(need, end)| blocking_reason(need, end))
				.unwrap_or(NotRunReason::FailFast);
			drop(end_map.insert(spec.id.clone(), TaskEnd::NotRun(reason)));
		}
	}
}

fn blocking_reason(need: &TaskId, end: &TaskEnd) -> Option<NotRunReason> {
	match end.clone() {
		TaskEnd::Passed => None,
		TaskEnd::Failed | TaskEnd::Stopped => Some(NotRunReason::NeedFailed(need.clone())),
		TaskEnd::NotRun(reason) => Some(reason),
	}
}
