use std::future;
use std::io;
use std::os::fd::{BorrowedFd, OwnedFd};

use clock::Clock;

use crate::real::interrupt_rule::InterruptRule;
use crate::real::raw_terminal::RawTerminal;
use crate::real::stdin_forward::StdinForward;

const SUSPEND: u8 = 0x1a;

pub(super) enum TerminalEvent {
	InputEnd,
	Key(Vec<u8>),
	StillAlive,
}

struct Passing<'input> {
	_raw: RawTerminal<'input>,
	stdin: StdinForward,
}

pub(super) struct PassthroughTerminal<'input> {
	passing: Option<Passing<'input>>,
	rule: InterruptRule,
}

impl<'input> PassthroughTerminal<'input> {
	pub(super) const fn active(&self) -> bool {
		self.passing.is_some()
	}

	pub(super) fn forward(&mut self, key: &[u8], clock: &dyn Clock) -> bool {
		let forwarded: Vec<u8> = key
			.iter()
			.copied()
			.filter(|byte| *byte != SUSPEND)
			.collect();
		self.passing
			.iter_mut()
			.for_each(|passing| passing.stdin.forward(&forwarded));
		self.rule.cancels(key, clock)
	}

	pub(super) fn idle() -> Self {
		Self {
			passing: None,
			rule: InterruptRule::default(),
		}
	}

	pub(super) async fn next(&mut self) -> TerminalEvent {
		tokio::select! {
			key = read_key(&mut self.passing) => key.map_or(TerminalEvent::InputEnd, TerminalEvent::Key),
			() = self.rule.expired() => TerminalEvent::StillAlive,
		}
	}

	pub(super) fn start(input: BorrowedFd<'input>, master: Option<OwnedFd>) -> Self {
		Self {
			passing: passing(input, master)
				.inspect_err(|error| tracing::debug!("cannot pass the terminal through: {error}"))
				.ok(),
			rule: InterruptRule::default(),
		}
	}

	pub(super) fn stop(&mut self) {
		self.passing = None;
		self.rule = InterruptRule::default();
	}
}

fn passing(input: BorrowedFd<'_>, master: Option<OwnedFd>) -> io::Result<Passing<'_>> {
	let stdin = StdinForward::open(input, master)?;
	RawTerminal::enter(input).map(|raw| Passing { stdin, _raw: raw })
}

async fn read_key(passing: &mut Option<Passing<'_>>) -> Option<Vec<u8>> {
	match passing.as_mut() {
		Some(active) => active.stdin.key().await,
		None => future::pending().await,
	}
}
