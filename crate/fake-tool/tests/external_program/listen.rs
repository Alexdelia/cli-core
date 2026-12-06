use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use assert_cmd::cargo_bin_cmd;

const HANG_GUARD: Duration = Duration::from_secs(4);
const RETRY: Duration = Duration::from_millis(10);
const RETRY_COUNT: usize = 350;

fn free_port() -> u16 {
	TcpListener::bind("127.0.0.1:0")
		.unwrap()
		.local_addr()
		.unwrap()
		.port()
}

fn connected(port: u16) -> bool {
	(0..RETRY_COUNT).any(|_| {
		let reached = TcpStream::connect(("127.0.0.1", port)).is_ok();
		if !reached {
			thread::sleep(RETRY);
		}
		reached
	})
}

#[test]
fn listen_prints_listening_and_accepts_on_every_port() {
	let port_list = [free_port(), free_port()];
	let probe = thread::spawn(move || port_list.map(connected));
	drop(
		cargo_bin_cmd!("fake-tool")
			.args(["listen", "--accept-count", "1"])
			.args(port_list.map(|port| port.to_string()))
			.timeout(HANG_GUARD)
			.assert()
			.success()
			.stdout("listening\n"),
	);
	assert_eq!(probe.join().expect("probe panicked"), [true, true]);
}

#[test]
fn listen_on_a_busy_port_fails_silently_on_stdout() {
	let busy = TcpListener::bind("127.0.0.1:0").unwrap();
	let port = busy.local_addr().unwrap().port();
	drop(
		cargo_bin_cmd!("fake-tool")
			.args(["listen", &port.to_string()])
			.timeout(HANG_GUARD)
			.assert()
			.failure()
			.stdout(""),
	);
}
