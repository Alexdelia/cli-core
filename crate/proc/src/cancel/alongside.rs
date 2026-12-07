use std::future;
use std::pin::pin;

pub(crate) async fn alongside<T>(
	main_future: impl Future<Output = T>,
	side_future: impl Future<Output = ()>,
) -> T {
	let mut main = pin!(main_future);
	let mut side = pin!(side_future);
	let mut side_done = false;
	future::poll_fn(|context| {
		if !side_done {
			side_done = side.as_mut().poll(context).is_ready();
		}
		main.as_mut().poll(context)
	})
	.await
}
