use crate::program::Program;

#[test]
fn debug_elides_a_secret_value() {
	let program = Program::new("deploy", "/work")
		.env("REGION", "eu")
		.secret_env("TOKEN", "hunter2");
	let text = format!("{program:?}");
	assert!(!text.contains("hunter2"), "{text}");
	assert!(text.contains("\"eu\""), "{text}");
	assert_eq!(
		format!("{:?}", program.env_list()[1]),
		"EnvSetting { name: \"TOKEN\", secret: true, .. }"
	);
	assert_eq!(
		format!("{:?}", program.env_list()[0]),
		"EnvSetting { name: \"REGION\", value: \"eu\", secret: false }"
	);
}
