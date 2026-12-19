use crate::{
	DynamicWorkSource, ResourceId, ResourceRequest, StaticWorkSource, WorkConstraint, WorkId,
	WorkKind, WorkSource as _, WorkSourceKind, WorkUnit,
};

fn unit(id: &str, name: &str) -> WorkUnit {
	WorkUnit::new(WorkId::new(id), name, WorkKind::Test, 1)
}

#[test]
fn static_source_reports_known_total_completed_remaining_and_take_order() {
	let mut source = StaticWorkSource::new(vec![unit("a", "first"), unit("b", "second")]);
	assert_eq!(source.kind(), WorkSourceKind::Static);
	assert_eq!(source.known_total(), 2);
	assert_eq!(source.completed(), 0);
	assert_eq!(source.remaining(), 2);

	let first = source.take_next().expect("first work unit");
	assert_eq!(first.id(), &WorkId::new("a"));
	assert_eq!(source.remaining(), 1);
	source.record_completed();
	assert_eq!(source.completed(), 1);

	let second = source.take_next().expect("second work unit");
	assert_eq!(second.id(), &WorkId::new("b"));
	source.record_completed();
	assert!(source.take_next().is_none());
	assert_eq!(source.remaining(), 0);
	assert_eq!(source.completed(), 2);
}

#[test]
fn dynamic_source_passes_queue_order_and_keeps_constraints() {
	let constrained = unit("a", "first")
		.with_constraint(WorkConstraint::Affinity("gpu".into()))
		.with_resource_request(ResourceRequest::new(ResourceId::new("database"), 1));
	let mut source = DynamicWorkSource::new(vec![constrained, unit("b", "second")]);
	assert_eq!(source.kind(), WorkSourceKind::Dynamic);
	assert_eq!(source.known_total(), 2);
	assert_eq!(source.remaining(), 2);

	let first = source.take_next().expect("first work unit");
	assert_eq!(first.id(), &WorkId::new("a"));
	assert_eq!(
		first.constraint_list(),
		&[WorkConstraint::Affinity("gpu".into())]
	);
	assert_eq!(
		first.resource_request_list(),
		&[ResourceRequest::new(ResourceId::new("database"), 1)]
	);

	let second = source.take_next().expect("second work unit");
	assert_eq!(second.id(), &WorkId::new("b"));
	assert_eq!(source.remaining(), 0);
}

#[test]
fn dynamic_source_takes_units_pushed_while_it_drains() {
	let mut source = DynamicWorkSource::new(vec![unit("a", "first")]);
	assert_eq!(
		source.take_next().map(|work| work.id().clone()),
		Some(WorkId::new("a"))
	);
	assert!(source.take_next().is_none());
	source.push(unit("b", "pushed"));
	assert_eq!(source.known_total(), 2);
	assert_eq!(source.remaining(), 1);
	assert_eq!(
		source.take_next().map(|work| work.id().clone()),
		Some(WorkId::new("b"))
	);
}

#[test]
fn dynamic_source_counts_completed_units() {
	let mut source = DynamicWorkSource::new(vec![unit("a", "first")]);
	assert_eq!(source.completed(), 0);
	source.record_completed();
	assert_eq!(source.completed(), 1);
}
