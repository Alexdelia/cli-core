use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

pub type Sleep = Pin<Box<dyn Future<Output = ()> + Send>>;

pub trait Clock: Send + Sync {
	fn detached(&self) -> Arc<dyn Clock>;
	fn elapsed(&self) -> Duration;
	fn now(&self) -> jiff::Timestamp;
	fn sleep(&self, duration: Duration) -> Sleep;
	fn sleep_until(&self, deadline: Duration) -> Sleep;
}
