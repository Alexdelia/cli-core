use std::fs;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use ui::ChildLine;

use crate::real_session::current_thread_runtime;

pub(crate) const TOKEN_NAME: &str = "PROCESS_EXIT_TOKEN";

const PROBE_INTERVAL: Duration = Duration::from_millis(10);
const PROBE_COUNT: usize = 100;

fn gone(pid: i32) -> bool {
	state(pid).is_none_or(|state| state == 'Z')
}

pub(crate) fn pid_list(line: &ChildLine) -> Vec<i32> {
	str::from_utf8(line.as_bytes())
		.unwrap()
		.split_whitespace()
		.map(str::parse)
		.collect::<Result<_, _>>()
		.unwrap()
}

pub(crate) fn state(pid: i32) -> Option<char> {
	let stat = fs::read(format!("/proc/{pid}/stat")).ok()?;
	let text = String::from_utf8_lossy(&stat).into_owned();
	let (_, rest) = text.rsplit_once(") ")?;
	rest.chars().next()
}

pub(crate) async fn still_alive(pid_list: &[i32]) -> Vec<i32> {
	let clock = SystemClock::start();
	let mut alive = pid_list.to_vec();
	for _ in 0..PROBE_COUNT {
		alive.retain(|pid| !gone(*pid));
		if alive.is_empty() {
			break;
		}
		clock.sleep(PROBE_INTERVAL).await;
	}
	alive
}

pub(crate) fn survivor_list(pid_list: &[i32]) -> Vec<i32> {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	runtime.block_on(still_alive(pid_list))
}

pub(crate) fn token_holder_list(token: &str) -> Vec<i32> {
	let entry = format!("{TOKEN_NAME}={token}");
	fs::read_dir("/proc")
		.unwrap()
		.flatten()
		.filter_map(|process| process.file_name().to_string_lossy().parse().ok())
		.filter(|pid| {
			fs::read(format!("/proc/{pid}/environ")).is_ok_and(|env| {
				env.split(|byte| *byte == 0)
					.any(|pair| pair == entry.as_bytes())
			})
		})
		.collect()
}

pub(crate) fn token_survivor_list(token: &str) -> Vec<i32> {
	survivor_list(&token_holder_list(token))
}
