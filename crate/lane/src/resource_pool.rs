use std::error::Error;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::ResourceId;
use crate::ResourceRequest;

#[derive(Debug)]
struct PoolState {
	available: u32,
	capacity: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResourceError {
	Exhausted {
		available: u32,
		requested: u32,
	},
	InvalidAmount,
	ResourceMismatch {
		expected: ResourceId,
		requested: ResourceId,
	},
	Unknown(ResourceId),
}

#[derive(Debug)]
pub struct ResourceGuard {
	amount: u32,
	held: bool,
	resource_id: ResourceId,
	state: Arc<Mutex<PoolState>>,
}

#[derive(Clone, Debug)]
pub struct ResourcePool {
	resource_id: ResourceId,
	state: Arc<Mutex<PoolState>>,
}

impl fmt::Display for ResourceError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Exhausted {
				available,
				requested,
			} => write!(
				f,
				"resource request needs {requested} but only {available} available"
			),
			Self::InvalidAmount => f.write_str("resource request amount must be positive"),
			Self::ResourceMismatch {
				expected,
				requested,
			} => write!(
				f,
				"resource request for `{requested}` does not match pool `{expected}`"
			),
			Self::Unknown(resource_id) => write!(f, "unknown resource `{resource_id}`"),
		}
	}
}

impl Error for ResourceError {}

impl ResourceGuard {
	#[must_use]
	pub const fn amount(&self) -> u32 {
		self.amount
	}

	pub fn release(mut self) {
		self.release_inner();
	}

	fn release_inner(&mut self) {
		if !self.held {
			return;
		}
		let mut state = lock_state(&self.state);
		state.available = state.available.saturating_add(self.amount);
		drop(state);
		self.held = false;
	}

	#[must_use]
	pub const fn resource_id(&self) -> &ResourceId {
		&self.resource_id
	}
}

impl Drop for ResourceGuard {
	fn drop(&mut self) {
		self.release_inner();
	}
}

impl ResourcePool {
	#[must_use]
	pub fn available(&self) -> u32 {
		lock_state(&self.state).available
	}

	#[must_use]
	pub fn capacity(&self) -> u32 {
		lock_state(&self.state).capacity
	}

	#[must_use]
	pub fn new(resource_id: ResourceId, capacity: u32) -> Self {
		Self {
			resource_id,
			state: Arc::new(Mutex::new(PoolState {
				available: capacity,
				capacity,
			})),
		}
	}

	pub fn request(&self, request: &ResourceRequest) -> Result<ResourceGuard, ResourceError> {
		if request.resource_id() != &self.resource_id {
			return Err(ResourceError::ResourceMismatch {
				expected: self.resource_id.clone(),
				requested: request.resource_id().clone(),
			});
		}
		if request.amount() == 0 {
			return Err(ResourceError::InvalidAmount);
		}
		let mut state = lock_state(&self.state);
		if request.amount() > state.available {
			return Err(ResourceError::Exhausted {
				available: state.available,
				requested: request.amount(),
			});
		}
		state.available = state.available.saturating_sub(request.amount());
		drop(state);
		Ok(ResourceGuard {
			amount: request.amount(),
			held: true,
			resource_id: self.resource_id.clone(),
			state: Arc::clone(&self.state),
		})
	}

	#[must_use]
	pub const fn resource_id(&self) -> &ResourceId {
		&self.resource_id
	}
}

fn lock_state(state: &Mutex<PoolState>) -> MutexGuard<'_, PoolState> {
	state.lock().unwrap_or_else(PoisonError::into_inner)
}
