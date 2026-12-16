use std::collections::BTreeMap;
use std::io;

use futures::future::LocalBoxFuture;
use pipeline::{Budget, Grant};

use crate::scheduler::job_state::{HeldResource, WorkKey};
use crate::{ResourceError, ResourceId, ResourcePool, ResourceRequest};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum AcquireError {
	Cancelled,
	Refused(String),
	Unavailable,
}

#[derive(Debug)]
pub(crate) struct WorkResources {
	pub grant: Option<Grant>,
	pub guard_list: Vec<HeldResource>,
}

#[derive(Debug)]
pub(crate) struct AcquireMessage {
	pub key: WorkKey,
	pub result: Result<WorkResources, AcquireError>,
}

pub(crate) struct ResourceState<'run> {
	budget: Option<&'run dyn Budget>,
	pool_map: BTreeMap<ResourceId, ResourcePool>,
}

impl<'run> ResourceState<'run> {
	pub(crate) fn add_pool(&mut self, pool: ResourcePool) {
		drop(self.pool_map.insert(pool.resource_id().clone(), pool));
	}

	#[must_use]
	pub(crate) fn new() -> Self {
		Self {
			budget: None,
			pool_map: BTreeMap::new(),
		}
	}

	pub(crate) fn request_job(
		&self,
		request_list: &[ResourceRequest],
	) -> Result<Vec<HeldResource>, AcquireError> {
		let combined = combine_request_list(request_list)?;
		let mut held_list = Vec::new();
		for request in combined {
			match request_one(&self.pool_map, &request) {
				Ok(held) => held_list.push(held),
				Err(error) => {
					drop(held_list);
					return Err(error);
				}
			}
		}
		Ok(held_list)
	}

	pub(crate) fn set_budget(&mut self, budget: &'run dyn Budget) {
		self.budget = Some(budget);
	}

	pub(crate) fn work_future(
		&self,
		key: WorkKey,
		request_list: Vec<ResourceRequest>,
		weight: u32,
	) -> LocalBoxFuture<'run, AcquireMessage> {
		let budget = self.budget;
		let pool_map = self.pool_map.clone();
		Box::pin(async move {
			let grant = match budget {
				Some(active_budget) if weight > 0 => match active_budget.acquire(weight).await {
					Ok(grant) => Some(grant),
					Err(error) => {
						return AcquireMessage {
							key,
							result: Err(AcquireError::Refused(budget_message(&error))),
						};
					}
				},
				Some(_) | None => None,
			};
			let result = request_from_pool_map(&pool_map, &request_list)
				.map(|guard_list| WorkResources { grant, guard_list });
			AcquireMessage { key, result }
		})
	}
}

const fn is_exhausted(error: &ResourceError) -> bool {
	matches!(error, ResourceError::Exhausted { available, requested } if *requested > *available)
}

fn budget_message(error: &io::Error) -> String {
	error.to_string()
}

fn combine_request_list(
	request_list: &[ResourceRequest],
) -> Result<Vec<ResourceRequest>, AcquireError> {
	let mut amount_map: BTreeMap<ResourceId, u32> = BTreeMap::new();
	for request in request_list {
		if request.amount() == 0 {
			return Err(AcquireError::Refused(
				"resource request amount must be positive".to_owned(),
			));
		}
		let amount = amount_map
			.get(request.resource_id())
			.copied()
			.unwrap_or(0)
			.checked_add(request.amount())
			.ok_or_else(|| AcquireError::Refused("resource amount overflow".to_owned()))?;
		let _previous = amount_map.insert(request.resource_id().clone(), amount);
	}
	Ok(amount_map
		.into_iter()
		.map(|(resource_id, amount)| ResourceRequest::new(resource_id, amount))
		.collect())
}

fn request_from_pool_map(
	pool_map: &BTreeMap<ResourceId, ResourcePool>,
	request_list: &[ResourceRequest],
) -> Result<Vec<HeldResource>, AcquireError> {
	let combined = combine_request_list(request_list)?;
	let mut held_list = Vec::new();
	for request in combined {
		match request_one(pool_map, &request) {
			Ok(held) => held_list.push(held),
			Err(error) => {
				drop(held_list);
				return Err(error);
			}
		}
	}
	Ok(held_list)
}

fn request_one(
	pool_map: &BTreeMap<ResourceId, ResourcePool>,
	request: &ResourceRequest,
) -> Result<HeldResource, AcquireError> {
	let Some(pool) = pool_map.get(request.resource_id()) else {
		return Err(AcquireError::Refused(format!(
			"unknown resource `{}`",
			request.resource_id()
		)));
	};
	match pool.request(request) {
		Ok(guard) => Ok(HeldResource {
			guard,
			request: request.clone(),
		}),
		Err(error) => {
			let refused = AcquireError::Refused(error.to_string());
			if is_exhausted(&error) {
				Err(AcquireError::Unavailable)
			} else {
				Err(refused)
			}
		}
	}
}
