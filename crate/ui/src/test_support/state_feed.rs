use crate::event::Record;
use crate::projection::RunState;

pub(crate) fn feed(state: &mut RunState, record_list: &[Record]) {
	for record in record_list {
		let _line = state.observe(record);
	}
}
