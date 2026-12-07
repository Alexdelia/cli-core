use rustix::io::write;
use std::io;

use super::output_source::OutputSource;
use super::pty_master::{PtyMaster, end_at_hang_up};
use super::pty_pair::{OutputProcessing, open_terminal};

fn terminal_flag<S>(_source: &S) -> bool
where
	S: OutputSource,
{
	S::TERMINAL
}

#[test]
fn hang_up_reads_as_end_of_file() {
	assert_eq!(end_at_hang_up(Ok(3)).unwrap(), 3);
	assert_eq!(
		end_at_hang_up(Err(io::Error::from_raw_os_error(5))).unwrap(),
		0
	);
	let failure = end_at_hang_up(Err(io::Error::from_raw_os_error(9))).unwrap_err();
	assert_eq!(failure.raw_os_error(), Some(9_i32));
}

#[tokio::test]
async fn master_reads_what_the_slave_writes_as_terminal_output() {
	let (master, slave) = open_terminal(None, OutputProcessing::Off).unwrap();
	let mut pty_master = PtyMaster::new(master).unwrap();
	let _written = write(&slave, b"hello\n").unwrap();
	let mut buffer = [0_u8; 16];
	let count = pty_master.read_into(&mut buffer).await.unwrap();
	assert_eq!(buffer.get(..count), Some(b"hello\n".as_slice()));
	assert!(terminal_flag(&pty_master));
	drop(slave);
	assert_eq!(pty_master.read_into(&mut buffer).await.unwrap(), 0);
}
