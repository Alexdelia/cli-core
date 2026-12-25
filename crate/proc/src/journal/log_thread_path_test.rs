use super::{QUEUE_BYTE_LIMIT, log_thread};
use crate::test_support::block_on::block_on;
use crate::test_support::child_chunk::child_chunk;
use crate::test_support::closed::closed;
use crate::test_support::reserved::reserved;
use crate::test_support::run_input::{PLAIN, header, stdio};
use std::env;
use std::fs;
use std::io;
use std::iter;
use std::path::{Component, Path, PathBuf};
use std::thread;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::private_root::private_root;
use ui::test_support::run_input::{at, task_start};
use ui::{EventLog, Stream, TaskOutcome, label};

fn relative(path: &Path) -> PathBuf {
	let depth = env::current_dir().unwrap().components().count();
	iter::repeat_n(Component::ParentDir, depth.saturating_sub(1))
		.chain(path.components().skip(1))
		.collect()
}

#[test]
fn relative_root_gives_absolute_paths() {
	let tmp = tempfile::tempdir().unwrap();
	let root = relative(&private_root(&tmp).unwrap());
	assert!(root.is_relative());
	let mut stdio = stdio(Box::new(io::sink()));
	let log = EventLog::open(&mut stdio, &root, header(), PLAIN, at(0), DEFAULT_RETENTION).unwrap();
	thread::scope(|scope| {
		let (journal, log_thread) =
			log_thread(scope, log, CancellationToken::new(), QUEUE_BYTE_LIMIT);
		let id = journal.start(at(1), task_start(label!("build"))).unwrap();
		let line = child_chunk(Stream::Stdout, &["built"]);
		journal.output(at(2), id, line, reserved(&journal, 1));
		let log_path = block_on(journal.log_path(id)).unwrap();
		assert!(journal.run_dir().is_absolute());
		assert!(log_path.is_absolute());
		assert_eq!(log_path, journal.run_dir().join("build.log"));
		assert_eq!(fs::read_to_string(&log_path).unwrap(), "built\n");
		let _: TaskOutcome =
			closed(log_thread.close(at(3), Duration::from_millis(3), false, false)).unwrap();
	});
}
