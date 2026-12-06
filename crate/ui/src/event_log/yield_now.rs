use std::future;
use std::task::Poll;

pub(super) fn yield_now() -> impl Future<Output = ()> {
	let mut yielded = false;
	future::poll_fn(move |context| {
		if yielded {
			Poll::Ready(())
		} else {
			yielded = true;
			context.waker().wake_by_ref();
			Poll::Pending
		}
	})
}
