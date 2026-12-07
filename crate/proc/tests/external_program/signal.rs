use std::fs;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;
use proc::{End, Interrupt, ProcessSignal, SignalSource as _};
use rustix::process::{Signal, getpid, kill_process};
use ui::test_support::recorded::recorded;
use ui::{ChildExit, ChildLine, Event, Record, Stream, TerminalSize, label};

use crate::real_session::{
	bash, current_thread_runtime, finished_any, live_size, output_list,
	real_live_session_interrupted, real_live_session_signaled, real_session_interrupted,
};

const LEADER_AND_MEMBER: &str =
	"trap 'echo leader' INT; ( trap 'echo member' INT; sleep 2 & wait ) & wait";
const LEADER_AND_CHILD: &str = "trap 'echo leader' INT; bash -c \"trap 'echo child; kill \\$!; exit 0' INT; sleep 2 & wait\"; true";
const RESIZED: TerminalSize = TerminalSize { rows: 10, cols: 40 };
const WELL_UNDER_GRACE: Duration = Duration::from_secs(3);
const PROBE_INTERVAL: Duration = Duration::from_millis(10);
const PROBE_COUNT: usize = 100;
const RESIZE_PROBE_COUNT: usize = 300;

struct GrandchildRun {
	alive: Vec<i32>,
	elapsed: Duration,
	finished: bool,
	pid_list: Vec<i32>,
}

fn delivered(raised: Interrupt) -> Option<Interrupt> {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	let mut stream = ProcessSignal.listen(&clock).unwrap();
	let signal = Signal::from_named_raw(raised.number())?;
	kill_process(getpid(), signal).unwrap();
	runtime.block_on(stream.next())
}

#[test]
fn process_signal_delivers_sigint() {
	assert_eq!(delivered(Interrupt::Interrupt), Some(Interrupt::Interrupt));
}

#[test]
fn process_signal_delivers_sigterm() {
	assert_eq!(delivered(Interrupt::Terminate), Some(Interrupt::Terminate));
}

#[test]
fn process_signal_delivers_sighup() {
	assert_eq!(delivered(Interrupt::Hangup), Some(Interrupt::Hangup));
}

#[test]
fn process_signal_delivers_sigwinch() {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	let mut stream = ProcessSignal.window_change(&clock).unwrap();
	kill_process(getpid(), Signal::WINCH).unwrap();
	assert_eq!(runtime.block_on(stream.next()), Some(()));
}

#[test]
fn sigwinch_redraws_a_live_session_without_output() {
	let size = live_size();
	let body_size = size.clone();
	let run = real_live_session_signaled(size, async |session, run_dir| {
		body_size.set(Some(RESIZED));
		kill_process(getpid(), Signal::WINCH).unwrap();
		for _ in 0..RESIZE_PROBE_COUNT {
			session.flushed().await;
			if resized_at_list(&recorded(run_dir).unwrap()).len() == 1 {
				break;
			}
			session.clock().sleep(PROBE_INTERVAL).await;
		}
		session.clock().now()
	});
	let body_end = run.value;
	let resized_at_list = resized_at_list(&run.record_list);
	assert_eq!(resized_at_list.len(), 1, "{:?}", run.record_list);
	assert!(resized_at_list[0] < body_end);
}

fn resized_at_list(record_list: &[Record]) -> Vec<Timestamp> {
	record_list
		.iter()
		.filter(|record| record.event == Event::Resized(RESIZED))
		.map(|record| record.at)
		.collect()
}

fn gone(pid: i32) -> bool {
	fs::read_to_string(format!("/proc/{pid}/stat")).map_or(true, |stat| {
		stat.rsplit_once(") ")
			.is_some_and(|(_, rest)| rest.starts_with('Z'))
	})
}

async fn still_alive(pid_list: &[i32]) -> Vec<i32> {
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

fn grandchild_run(interrupt_list: Vec<(Duration, Interrupt)>) -> GrandchildRun {
	let run = real_session_interrupted(interrupt_list, async |session| {
		let program = bash("echo $$; sleep 100 & echo $!; wait").capture_stdout();
		let finished = session.run(label!("bash"), None, program).await.unwrap();
		let pid_list = String::from_utf8(finished.stdout)
			.unwrap()
			.split_whitespace()
			.map(str::parse)
			.collect::<Result<Vec<i32>, _>>()
			.unwrap();
		let alive = still_alive(&pid_list).await;
		(pid_list, alive)
	});
	let (pid_list, alive) = run.value;
	GrandchildRun {
		alive,
		elapsed: run.elapsed,
		finished: finished_any(&run.record_list),
		pid_list,
	}
}

fn assert_both_gone(run: &GrandchildRun) {
	assert_eq!(run.pid_list.len(), 2);
	assert!(run.alive.is_empty(), "{:?} still alive", run.alive);
	assert!(run.elapsed < WELL_UNDER_GRACE);
	assert!(run.finished);
}

#[test]
fn interrupt_reaches_grandchild() {
	let run = grandchild_run(vec![
		(Duration::from_millis(500), Interrupt::Interrupt),
		(Duration::from_secs(1), Interrupt::Interrupt),
	]);
	assert_both_gone(&run);
}

#[test]
fn forwarded_terminate_alone_reaches_grandchild() {
	let run = grandchild_run(vec![(Duration::from_millis(500), Interrupt::Terminate)]);
	assert_both_gone(&run);
	assert!(run.elapsed < Duration::from_secs(1));
}

#[test]
fn second_interrupt_kills_a_member_outliving_its_leader() {
	let interrupt_list = vec![
		(Duration::from_millis(300), Interrupt::Interrupt),
		(Duration::from_millis(600), Interrupt::Interrupt),
	];
	let run = real_session_interrupted(interrupt_list, async |session| {
		let program = bash("sleep 37 >/dev/null 2>&1 & echo $!; wait").capture_stdout();
		let finished = session.run(label!("bash"), None, program).await.unwrap();
		let pid: i32 = String::from_utf8(finished.stdout)
			.unwrap()
			.trim()
			.parse()
			.unwrap();
		still_alive(&[pid]).await
	});
	let alive = run.value;
	assert!(alive.is_empty(), "{alive:?} still alive");
	assert!(run.elapsed < WELL_UNDER_GRACE);
}

#[test]
fn interrupt_reaches_a_child_on_a_pty() {
	let interrupt_list = vec![(Duration::from_millis(300), Interrupt::Interrupt)];
	let run = real_live_session_interrupted(live_size(), interrupt_list, async |session| {
		let program =
			bash("trap 'echo caught; exit 130' INT; [ -t 1 ] && echo ready; sleep 5; echo missed");
		session.run(label!("bash"), None, program).await
	});
	let finished = run.value.unwrap();
	assert_eq!(finished.end, End::Exited(Some(ChildExit::Code(130))));
	assert_eq!(
		output_list(&run.record_list),
		[
			(Stream::Stdout, ChildLine::new("ready")),
			(Stream::Stdout, ChildLine::new("caught")),
		]
	);
	assert_eq!(run.interrupt, Some(Interrupt::Interrupt));
	assert!(run.elapsed < Duration::from_secs(2));
}

#[test]
fn interrupt_leader_spares_the_group() {
	let interrupt_list = vec![(Duration::from_millis(500), Interrupt::Interrupt)];
	let run = real_session_interrupted(interrupt_list, async |session| {
		let program = bash(LEADER_AND_MEMBER).interrupt_leader();
		session.run(label!("bash"), None, program).await
	});
	drop(run.value.unwrap());
	let line_list: Vec<ChildLine> = output_list(&run.record_list)
		.into_iter()
		.map(|(_, line)| line)
		.collect();
	assert_eq!(line_list, [ChildLine::new("leader")]);
}

#[test]
fn interrupt_leader_child_reaches_the_leader_child_alone() {
	let interrupt_list = vec![(Duration::from_millis(500), Interrupt::Interrupt)];
	let run = real_session_interrupted(interrupt_list, async |session| {
		let program = bash(LEADER_AND_CHILD).interrupt_leader_child();
		session.run(label!("bash"), None, program).await
	});
	let outcome = run.value.unwrap();
	assert_eq!(outcome.end, End::Exited(Some(ChildExit::Code(0))));
	let line_list: Vec<ChildLine> = output_list(&run.record_list)
		.into_iter()
		.map(|(_, line)| line)
		.collect();
	assert_eq!(line_list, [ChildLine::new("child")]);
	assert!(run.elapsed < WELL_UNDER_GRACE);
}

#[test]
fn interrupt_leader_child_without_a_child_reaches_the_leader() {
	let interrupt_list = vec![(Duration::from_millis(300), Interrupt::Interrupt)];
	let run = real_session_interrupted(interrupt_list, async |session| {
		let program = bash("exec sleep 37").interrupt_leader_child();
		session.run(label!("bash"), None, program).await
	});
	let outcome = run.value.unwrap();
	assert_eq!(outcome.end, End::Exited(Some(ChildExit::Signal(2))));
	assert!(run.elapsed < WELL_UNDER_GRACE);
}
