use tokio::runtime::Builder;

pub(crate) fn block_on<F>(future: F) -> F::Output
where
	F: Future,
{
	Builder::new_current_thread()
		.build()
		.unwrap()
		.block_on(future)
}
