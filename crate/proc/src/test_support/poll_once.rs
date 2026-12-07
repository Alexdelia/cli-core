use std::pin::Pin;
use std::task::{Context, Poll, Waker};

pub(crate) fn poll_once<F>(future: Pin<&mut F>) -> Option<F::Output>
where
	F: Future,
{
	match future.poll(&mut Context::from_waker(Waker::noop())) {
		Poll::Ready(output) => Some(output),
		Poll::Pending => None,
	}
}
