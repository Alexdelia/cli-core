use crate::{ResourceError, ResourceId, ResourcePool, ResourceRequest};

#[test]
fn resource_pool_tracks_capacity_requests_and_explicit_release() {
	let database = ResourceId::new("database");
	let pool = ResourcePool::new(database.clone(), 2);
	assert_eq!(pool.capacity(), 2);
	assert_eq!(pool.available(), 2);

	let first = pool
		.request(&ResourceRequest::new(database.clone(), 1))
		.expect("first guard");
	let second = pool
		.request(&ResourceRequest::new(database.clone(), 1))
		.expect("second guard");
	assert_eq!(pool.available(), 0);
	assert_eq!(
		pool.request(&ResourceRequest::new(database, 1))
			.unwrap_err(),
		ResourceError::Exhausted {
			requested: 1,
			available: 0,
		}
	);

	first.release();
	assert_eq!(pool.available(), 1);
	drop(second);
	assert_eq!(pool.available(), 2);
}

#[test]
fn resource_request_matches_pool_resource_and_positive_amount() {
	let pool = ResourcePool::new(ResourceId::new("database"), 2);
	assert_eq!(
		pool.request(&ResourceRequest::new(ResourceId::new("cache"), 1))
			.unwrap_err(),
		ResourceError::ResourceMismatch {
			expected: ResourceId::new("database"),
			requested: ResourceId::new("cache"),
		}
	);
	assert_eq!(
		pool.request(&ResourceRequest::new(ResourceId::new("database"), 0))
			.unwrap_err(),
		ResourceError::InvalidAmount
	);
	assert_eq!(pool.available(), 2);
}
