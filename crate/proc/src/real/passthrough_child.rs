use ui::Stream;

use super::output_reader::OutputReader;
use super::process_child::ProcessChild;
use super::pty_master::PtyMaster;
use super::pty_pair::PtyPair;
use super::spawn::spawn_in_session;
use crate::program::{Program, UninheritedEnv};
use crate::runner::{Child, SpawnError};

pub(super) fn spawn_passthrough<'child>(
	program: &Program,
	uninherited: UninheritedEnv,
	pair: PtyPair,
) -> Result<Box<dyn Child + 'child>, SpawnError> {
	let (master, slave) = pair.into_parts();
	spawn_in_session(program, uninherited, slave).map(|process| {
		let output = OutputReader::passing_through(master, Stream::Stdout);
		ProcessChild::<PtyMaster, PtyMaster>::boxed_with(process, Some(output), None)
	})
}
