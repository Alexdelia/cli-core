use std::collections::BTreeMap;

use crate::{Lane, LaneId};

#[test]
fn a_lane_carries_its_environment() {
	let lane = Lane::new(LaneId::new("lane-1"), "marker")
		.with_environment("PORT".to_owned(), "5432".to_owned());
	assert_eq!(
		lane.environment(),
		&BTreeMap::from([("PORT".to_owned(), "5432".to_owned())])
	);
	assert!(
		Lane::new(LaneId::new("lane-2"), "marker")
			.environment()
			.is_empty()
	);
}
