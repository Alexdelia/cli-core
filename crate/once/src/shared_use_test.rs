use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use crate::test_support::{NOW, ScratchStore, sample_key, sample_run};
use crate::{Store, StoreSize, SweepReport};

const ROUND_COUNT: usize = 60;

fn use_every_area(store: &Store, name: &str) {
	let key = sample_key(name);
	for round in 0..ROUND_COUNT {
		let content = format!("{name}-{round}");
		store.put_value(&key, content.as_bytes()).unwrap();
		let value = store.value(&key, NOW).unwrap();
		assert!(value.is_none_or(|found| found == content.as_bytes()));
		store.push_record(&key, content.as_bytes(), 2, NOW).unwrap();
		assert!(store.record_list(&key).unwrap().len() <= 2);
		let good = sample_key(&content);
		store.ledger(&key).unwrap().add(&[good]).unwrap();
		let lead = store.flight(&key).try_lead(&sample_run(name)).unwrap();
		drop(lead);
	}
}

#[test]
fn every_use_survives_a_concurrent_clear_and_sweep() {
	let scratch = ScratchStore::new().unwrap();
	let done = AtomicBool::new(false);
	thread::scope(|scope| {
		let cleaner = scope.spawn(|| {
			while !done.load(Ordering::Acquire) {
				let _: StoreSize = scratch.store.clear().unwrap();
				let _: SweepReport = scratch.store.sweep(NOW, Duration::ZERO).unwrap();
			}
		});
		let user_list = ["a", "b", "c"].map(|name| {
			let store = ScratchStore::reopened(scratch.store.root());
			scope.spawn(move || use_every_area(&store, name))
		});
		let outcome_list = user_list.map(thread::ScopedJoinHandle::join);
		done.store(true, Ordering::Release);
		cleaner.join().unwrap();
		for outcome in outcome_list {
			outcome.unwrap();
		}
	});
}

#[test]
fn reader_sees_a_whole_value_while_it_is_replaced() {
	const BYTE_COUNT: usize = 0x4_0000;
	let scratch = ScratchStore::new().unwrap();
	let key = sample_key("lint");
	let content_list = [vec![b'a'; BYTE_COUNT], vec![b'b'; BYTE_COUNT]];
	scratch.store.put_value(&key, &content_list[0]).unwrap();
	thread::scope(|scope| {
		let writer = scope.spawn(|| {
			for content in content_list.iter().cycle().take(ROUND_COUNT) {
				scratch.store.put_value(&key, content).unwrap();
			}
		});
		while !writer.is_finished() {
			let value = scratch.store.value(&key, NOW).unwrap().unwrap();
			assert!(content_list.contains(&value));
		}
		writer.join().unwrap();
	});
}
