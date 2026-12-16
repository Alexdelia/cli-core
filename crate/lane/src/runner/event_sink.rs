use crate::Event;

pub trait EventSink {
	fn emit(&mut self, event: Event);
}
