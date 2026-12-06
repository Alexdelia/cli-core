use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::io;
use std::rc::Rc;

use futures::FutureExt as _;
use futures::future::{LocalBoxFuture, join_all};

use crate::{Budget, Grant, Job, TaskId, TaskSpec};

pub(crate) type Granting<'this> = LocalBoxFuture<'this, (TaskId, io::Result<Grant>)>;

pub(crate) fn elastic_wave<'this>(
	(job, budget): (&'this dyn Job, &'this dyn Budget),
	waiting: &Rc<Cell<u32>>,
	spec_list: &[&TaskSpec],
) -> Vec<Granting<'this>> {
	let id_list: Vec<TaskId> = spec_list.iter().map(|spec| spec.id.clone()).collect();
	let need_set = Rc::new(RefCell::new(BTreeSet::new()));
	let probed = probe(job, id_list, Rc::clone(&need_set), Rc::clone(waiting)).shared();
	spec_list
		.iter()
		.map(|spec| {
			let id = spec.id.clone();
			let weight = spec.weight;
			let probe_done = probed.clone();
			let need_set_ref = Rc::clone(&need_set);
			let waiting_ref = Rc::clone(waiting);
			let granting: Granting<'this> = Box::pin(async move {
				probe_done.await;
				if !need_set_ref.borrow().contains(&id) {
					return (id, budget.acquire(0).await);
				}
				let share = || waiting_ref.get();
				let grant = budget.acquire_at_least(weight, &share).await;
				waiting_ref.set(waiting_ref.get().saturating_sub(1));
				(id, grant)
			});
			granting
		})
		.collect()
}

fn probe(
	job: &dyn Job,
	id_list: Vec<TaskId>,
	need_set: Rc<RefCell<BTreeSet<TaskId>>>,
	waiting: Rc<Cell<u32>>,
) -> LocalBoxFuture<'_, ()> {
	Box::pin(async move {
		let answer_list = join_all(id_list.iter().map(|id| job.needs_slots(id))).await;
		let needing: Vec<TaskId> = id_list
			.into_iter()
			.zip(answer_list)
			.filter_map(|(id, needs)| needs.then_some(id))
			.collect();
		waiting.set(
			waiting
				.get()
				.saturating_add(u32::try_from(needing.len()).unwrap_or(u32::MAX)),
		);
		need_set.borrow_mut().extend(needing);
	})
}
