use tokio::io::AsyncWriteExt as _;
use tokio::net::unix::pipe::pipe;

use super::output_source::OutputSource;

fn terminal_flag<S>(_source: &S) -> bool
where
	S: OutputSource,
{
	S::TERMINAL
}

#[tokio::test]
async fn pipe_reads_through_the_blanket_impl_and_is_not_a_terminal() {
	let (mut sender, mut receiver) = pipe().unwrap();
	sender.write_all(b"out\n").await.unwrap();
	let mut buffer = [0_u8; 8];
	let count = receiver.read_into(&mut buffer).await.unwrap();
	assert_eq!(buffer.get(..count), Some(b"out\n".as_slice()));
	assert!(!terminal_flag(&receiver));
}
