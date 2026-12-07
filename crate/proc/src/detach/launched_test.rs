use std::time::Duration;

use clock::{Clock as _, SystemClock};

use super::launched::Launched;
use super::start::detach;
use crate::program::{Program, UninheritedEnv};

const PROBE_INTERVAL: Duration = Duration::from_millis(10);
const PROBE_COUNT: usize = 500;

#[test]
fn fixed_launch_is_running_or_gone() {
	assert!(!Launched::running().exited());
	assert!(Launched::gone().exited());
}

#[tokio::test]
async fn detached_child_that_ends_is_exited() {
	let program = Program::new("true", "/");
	let launched = detach(&program, UninheritedEnv::NONE).unwrap();
	let clock = SystemClock::start();
	let mut ended = launched.exited();
	for _ in 0..PROBE_COUNT {
		if ended {
			break;
		}
		clock.sleep(PROBE_INTERVAL).await;
		ended = launched.exited();
	}
	assert!(ended);
}
