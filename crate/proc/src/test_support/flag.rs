use std::sync::{Arc, Condvar, Mutex};

#[derive(Clone, Default)]
pub(crate) struct Flag(Arc<FlagState>);

#[derive(Default)]
struct FlagState {
	changed: Condvar,
	raised: Mutex<bool>,
}

impl Flag {
	pub(crate) fn raise(&self) {
		*self.0.raised.lock().unwrap() = true;
		self.0.changed.notify_all();
	}

	pub(crate) fn wait(&self) {
		let _guard = self
			.0
			.changed
			.wait_while(self.0.raised.lock().unwrap(), |raised| !*raised)
			.unwrap();
	}
}
