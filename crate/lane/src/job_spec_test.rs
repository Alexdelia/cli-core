use crate::{
	Job, JobId, JobSpec, ReleasePoint, ReleaseStage, ResourceId, ResourceRequest, WorkId, WorkKind,
	WorkUnit,
};

#[test]
fn job_tree_specs_keep_children_work_resources_and_release_points() {
	let work = WorkUnit::new(WorkId::new("work-1"), "compile", WorkKind::Build, 3);
	let request = ResourceRequest::new(ResourceId::new("database"), 1);
	let release = ReleasePoint::resource(ReleaseStage::BeforeChildJob, ResourceId::new("database"));
	let child = JobSpec::new(Job::new(JobId::new("child"), "child job")).with_work_unit(
		WorkUnit::new(WorkId::new("work-2"), "test", WorkKind::Test, 1),
	);

	let spec = JobSpec::new(Job::new(JobId::new("root"), "root job"))
		.with_work_unit(work.clone())
		.with_child_job(child.clone())
		.with_resource_request(request.clone())
		.with_release_point(release.clone());

	assert_eq!(spec.id(), &JobId::new("root"));
	assert_eq!(spec.name(), "root job");
	assert_eq!(spec.job(), &Job::new(JobId::new("root"), "root job"));
	assert_eq!(spec.work_unit_list()[0].kind(), WorkKind::Build);
	assert_eq!(spec.work_unit_list().len(), 1);
	assert_eq!(spec.work_unit_list()[0], work);
	assert_eq!(spec.child_job_list().len(), 1);
	assert_eq!(spec.child_job_list()[0], child);
	assert_eq!(spec.resource_request_list(), &[request]);
	assert_eq!(spec.release_point_list().len(), 1);
	assert_eq!(spec.release_point_list()[0], release);
	assert_eq!(
		spec.release_point_list()[0].stage(),
		ReleaseStage::BeforeChildJob
	);
	assert_eq!(
		spec.release_point_list()[0].resource_id(),
		Some(&ResourceId::new("database"))
	);
}
