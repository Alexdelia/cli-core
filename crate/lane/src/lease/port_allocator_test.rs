use std::array;
use std::collections::BTreeSet;
use std::iter;
use std::path::Path;
use std::sync::Mutex;
use std::thread;

use tempfile::TempDir;

use super::{Failure, PortAllocator, PortGuard, PortProbe, PortRange};

struct FakeProbe {
	busy: BTreeSet<u16>,
	probed: Mutex<Vec<u16>>,
}

impl FakeProbe {
	fn busy(port_list: impl IntoIterator<Item = u16>) -> Self {
		Self {
			busy: port_list.into_iter().collect(),
			probed: Mutex::new(Vec::new()),
		}
	}

	fn empty() -> Self {
		Self::busy(iter::empty())
	}

	fn probed(&self) -> Vec<u16> {
		self.probed.lock().unwrap().clone()
	}
}

impl PortProbe for FakeProbe {
	fn is_free(&self, port: u16) -> bool {
		self.probed.lock().unwrap().push(port);
		!self.busy.contains(&port)
	}
}

fn range(start: u16, end: u16) -> PortRange {
	PortRange::new(start, end)
}

fn make_allocator<'probe>(
	root: &Path,
	port_range: PortRange,
	probe: &'probe dyn PortProbe,
	start: u64,
) -> PortAllocator<'probe> {
	PortAllocator::new(root, "port", port_range, probe, start)
}

fn ports(guard_list: &[PortGuard]) -> Vec<u16> {
	guard_list.iter().map(PortGuard::port).collect()
}

#[test]
fn lease_skips_busy_and_leased_and_rotates_candidates() {
	let sandbox = TempDir::new().unwrap();
	let probe = FakeProbe::busy([30000]);
	let pool = make_allocator(sandbox.path(), range(30000, 30004), &probe, 2);
	let first = pool.lease(2).unwrap();
	assert_eq!(ports(&first), [30002, 30003]);
	let second = pool.lease(2).unwrap();
	assert_eq!(ports(&second), [30004, 30001]);
	let wrapped = make_allocator(sandbox.path(), range(30000, 30002), &probe, 4);
	drop(first);
	drop(second);
	let held = wrapped.lease(1).unwrap();
	assert_eq!(ports(&held), [30001]);
}

#[test]
fn probe_conflict_skips_busy_without_probing_leased_ports() {
	let sandbox = TempDir::new().unwrap();
	let initial_probe = FakeProbe::empty();
	let first_allocator = make_allocator(sandbox.path(), range(30000, 30003), &initial_probe, 0);
	let first = first_allocator.lease(2).unwrap();
	assert_eq!(ports(&first), [30000, 30001]);
	let second_probe = FakeProbe::busy([30002]);
	let second_allocator = make_allocator(sandbox.path(), range(30000, 30003), &second_probe, 0);
	let second = second_allocator.lease(1).unwrap();
	assert_eq!(ports(&second), [30003]);
	assert_eq!(second_probe.probed(), [30002, 30003]);
}

#[test]
fn exhausted_pool_reports_error_and_releases_partial_guards() {
	let sandbox = TempDir::new().unwrap();
	let busy_probe = FakeProbe::busy([30000, 30001]);
	let busy = make_allocator(sandbox.path(), range(30000, 30001), &busy_probe, 0);
	assert_eq!(
		busy.lease(1).unwrap_err(),
		Failure::PoolExhausted {
			range: range(30000, 30001),
		}
	);
	let probe = FakeProbe::empty();
	let short = make_allocator(sandbox.path(), range(30002, 30004), &probe, 0);
	assert_eq!(
		short.lease(4).unwrap_err(),
		Failure::PoolExhausted {
			range: range(30002, 30004),
		}
	);
	let all = short.lease(3).unwrap();
	assert_eq!(ports(&all), [30002, 30003, 30004]);
}

#[test]
fn invalid_range_is_refused_before_creating_paths() {
	let sandbox = TempDir::new().unwrap();
	let probe = FakeProbe::empty();
	let invalid_range = range(30002, 30000);
	let pool = make_allocator(sandbox.path(), invalid_range, &probe, 0);
	assert_eq!(
		pool.lease(1).unwrap_err(),
		Failure::InvalidRange {
			range: invalid_range,
		}
	);
	assert!(!sandbox.path().join("port").exists());
	assert!(!sandbox.path().join("pool.lock").exists());
}

#[test]
fn exact_lease_is_all_or_nothing_and_unprobed_ignores_busy() {
	let sandbox = TempDir::new().unwrap();
	let probe = FakeProbe::busy([6003]);
	let pool = make_allocator(sandbox.path(), range(30000, 30004), &probe, 0);
	assert!(pool.lease_exact(&[8083, 6003]).unwrap().is_none());
	let both = pool.lease_exact(&[8084, 6004]).unwrap().unwrap();
	assert_eq!(ports(&both), [8084, 6004]);
	let unprobed = pool.lease_exact_unprobed(&[6003]).unwrap().unwrap();
	assert_eq!(ports(&unprobed), [6003]);
	assert!(pool.lease_exact_unprobed(&[6003]).unwrap().is_none());
}

#[test]
fn guard_release_and_drop_free_ports() {
	let sandbox = TempDir::new().unwrap();
	let probe = FakeProbe::empty();
	let pool = make_allocator(sandbox.path(), range(30000, 30000), &probe, 0);
	let first = pool.lease(1).unwrap();
	assert_eq!(ports(&first), [30000]);
	let guard = first.into_iter().next().unwrap();
	guard.release();
	let second = pool.lease(1).unwrap();
	assert_eq!(ports(&second), [30000]);
	drop(second);
	let third = pool.lease(1).unwrap();
	assert_eq!(ports(&third), [30000]);
}

#[test]
fn join_keeps_port_until_last_guard_and_refuses_free_port() {
	let sandbox = TempDir::new().unwrap();
	let probe = FakeProbe::empty();
	let pool = make_allocator(sandbox.path(), range(30000, 30000), &probe, 0);
	assert_eq!(
		pool.join(30000).unwrap_err(),
		Failure::NotLeased { port: 30000 }
	);
	let leased = pool.lease(1).unwrap();
	let joined = pool.join(30000).unwrap();
	assert_eq!(joined.port(), 30000);
	drop(leased);
	assert_eq!(
		pool.lease(1).unwrap_err(),
		Failure::PoolExhausted {
			range: range(30000, 30000),
		}
	);
	drop(joined);
	let reacquired = pool.lease(1).unwrap();
	assert_eq!(ports(&reacquired), [30000]);
}

#[test]
fn path_key_places_pool_and_port_locks_and_rejects_traversal() {
	let sandbox = TempDir::new().unwrap();
	let probe = FakeProbe::empty();
	let pool = make_allocator(sandbox.path(), range(30000, 30000), &probe, 0);
	let guard = pool.lease(1).unwrap();
	assert!(sandbox.path().join("pool.lock").exists());
	assert!(sandbox.path().join("port/30000.lock").exists());
	drop(guard);
	let invalid = PortAllocator::new(sandbox.path(), "../port", range(30000, 30000), &probe, 0);
	assert_eq!(
		invalid.lease(1).unwrap_err(),
		Failure::InvalidKey {
			key: "../port".to_owned(),
		}
	);
}

#[test]
fn concurrent_allocators_never_share_ports() {
	let sandbox = TempDir::new().unwrap();
	let probe = FakeProbe::empty();
	let guard_list = thread::scope(|scope| {
		let handle_list: [_; 8] = array::from_fn(|_| {
			let root = sandbox.path();
			let probe_ref = &probe;
			scope.spawn(move || {
				make_allocator(root, range(30000, 30015), probe_ref, 0)
					.lease(2)
					.unwrap()
			})
		});
		handle_list
			.into_iter()
			.flat_map(|handle| handle.join().unwrap())
			.collect::<Vec<PortGuard>>()
	});
	let mut collected = ports(&guard_list);
	collected.sort_unstable();
	assert_eq!(collected, (30000..=30015).collect::<Vec<u16>>());
}
