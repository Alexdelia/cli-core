use std::collections::VecDeque;

use clock::Clock;
use proc::{Child, ChildEvent, LocalFuture, Program, Runner, SpawnError};
use ui::{ChildExit, Stream};

const STDERR_TAIL: usize = 3;

#[derive(Debug)]
pub struct BareEnd {
	pub exit: Option<ChildExit>,
	pub stderr_first: Option<String>,
	pub stderr_tail: Vec<String>,
	pub stdout: String,
}

impl BareEnd {
	#[must_use]
	pub fn passed(&self) -> bool {
		self.exit == Some(ChildExit::Code(0))
	}
}

pub fn bare_run<'run>(
	runner: &'run dyn Runner,
	program: &'run Program,
	clock: &'run dyn Clock,
) -> LocalFuture<'run, Result<BareEnd, SpawnError>> {
	Box::pin(async move {
		let child = runner.spawn(program, None, clock)?;
		Ok(bare_end(child).await)
	})
}

pub fn bare_end<'run>(mut child: Box<dyn Child + 'run>) -> LocalFuture<'run, BareEnd> {
	Box::pin(async move {
		let mut stdout = Vec::new();
		let mut stderr_first = None;
		let mut stderr_tail = VecDeque::new();
		let exit = loop {
			match child.next().await {
				Some(ChildEvent::Chunk(chunk)) => {
					for line in chunk.line_list.iter().chain(&chunk.partial) {
						if chunk.stream == Stream::Stdout {
							stdout.extend_from_slice(line.as_bytes());
							stdout.push(b'\n');
						} else {
							let text = String::from_utf8_lossy(line.as_bytes()).into_owned();
							if stderr_first.is_none() && !text.trim().is_empty() {
								stderr_first = Some(text.clone());
							}
							stderr_tail.push_back(text);
							if stderr_tail.len() > STDERR_TAIL {
								let _dropped = stderr_tail.pop_front();
							}
						}
					}
				}
				Some(ChildEvent::Exited(exit)) => break exit,
				None => break None,
				Some(_) => {}
			}
		};
		BareEnd {
			exit,
			stderr_first,
			stderr_tail: stderr_tail.into(),
			stdout: String::from_utf8_lossy(&stdout).into_owned(),
		}
	})
}
