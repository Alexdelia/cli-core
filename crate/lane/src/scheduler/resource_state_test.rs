use crate::ResourceError;
use crate::scheduler::resource_state::{AcquireError, ResourceState};
use crate::test_support::request;

#[test]
fn requests_overflowing_one_resource_are_refused() {
	let refused = ResourceState::new()
		.request_job(&[request("slot", u32::MAX), request("slot", 1)])
		.unwrap_err();
	assert_eq!(
		refused,
		AcquireError::Refused("resource amount overflow".to_owned())
	);
}

#[test]
fn an_exhausted_pool_is_unavailable_and_any_other_error_refused() {
	let exhausted = ResourceError::Exhausted {
		available: 0,
		requested: 1,
	};
	assert_eq!(AcquireError::from(exhausted), AcquireError::Unavailable);
	assert_eq!(
		AcquireError::from(ResourceError::InvalidAmount),
		AcquireError::Refused("resource request amount must be positive".to_owned())
	);
}
