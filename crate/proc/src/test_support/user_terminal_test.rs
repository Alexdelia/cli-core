use std::os::fd::OwnedFd;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use rustix::io::{read, write};
use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
use ui::TerminalSize;

use super::user_terminal::{Cue, UserTerminal};

const SIZE: TerminalSize = TerminalSize { rows: 24, cols: 80 };
const TASK_LENGTH: Duration = Duration::from_millis(60);

fn raw(slave: &OwnedFd) {
	let mut termios = tcgetattr(slave).unwrap();
	termios
		.local_modes
		.remove(LocalModes::ICANON | LocalModes::ECHO);
	tcsetattr(slave, OptionalActions::Now, &termios).unwrap();
}

#[tokio::test]
async fn user_reads_what_the_program_wrote() {
	let (mut user, slave) = UserTerminal::open(SIZE).unwrap();
	let _: usize = write(&slave, b"hello\n").unwrap();
	user.read_until(|screen| screen.ends_with(b"hello\n"))
		.await
		.unwrap();
	assert_eq!(user.screen(), b"hello\n");
	assert!(user.shows(b"ell"));
	assert!(!user.shows(b"bye"));
}

#[tokio::test]
async fn read_until_ends_at_hang_up() {
	let (mut user, slave) = UserTerminal::open(SIZE).unwrap();
	let _: usize = write(&slave, b"last\n").unwrap();
	drop(slave);
	user.read_until(|_| false).await.unwrap();
	assert!(user.shows(b"last"));
}

#[tokio::test]
async fn user_key_reaches_the_program() {
	let (user, slave) = UserTerminal::open(SIZE).unwrap();
	user.press(b"k\n").unwrap();
	let mut buffer = [0; 8];
	let count = read(&slave, &mut buffer).unwrap();
	assert_eq!(buffer.get(..count), Some(&b"k\n"[..]));
}

#[tokio::test]
async fn terminal_is_cooked_until_the_program_goes_raw() {
	let (user, slave) = UserTerminal::open(SIZE).unwrap();
	assert!(user.is_cooked().unwrap());
	raw(&slave);
	assert!(!user.is_cooked().unwrap());
}

#[tokio::test]
async fn script_presses_a_key_once_its_cue_shows() {
	let clock = SystemClock::start();
	let (mut user, slave) = UserTerminal::open(SIZE).unwrap();
	let _: usize = write(&slave, b"ready\n").unwrap();
	let script = vec![(Cue::Shown(b"ready"), b"go\n".to_vec())];
	let task = async { clock.sleep(TASK_LENGTH).await };
	user.alongside(&clock, task, script).await;
	let mut buffer = [0; 8];
	let count = read(&slave, &mut buffer).unwrap();
	assert_eq!(buffer.get(..count), Some(&b"go\n"[..]));
}

#[tokio::test]
async fn script_presses_a_key_once_the_program_is_raw() {
	let clock = SystemClock::start();
	let (mut user, slave) = UserTerminal::open(SIZE).unwrap();
	raw(&slave);
	let script = vec![(Cue::Raw, b"r".to_vec())];
	let task = async { clock.sleep(TASK_LENGTH).await };
	user.alongside(&clock, task, script).await;
	let mut buffer = [0; 8];
	let count = read(&slave, &mut buffer).unwrap();
	assert_eq!(buffer.get(..count), Some(&b"r"[..]));
}
