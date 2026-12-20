use crate::Loaded;
use crate::load;
use crate::test_support::demo_schema::DemoSchema;
use crate::test_support::sandbox::Sandbox;
use app::test_support::demo_app::DEMO;

pub(crate) fn loaded(sandbox: &Sandbox) -> Loaded<DemoSchema> {
	load::<DemoSchema>(DEMO, &sandbox.env, &()).unwrap()
}
