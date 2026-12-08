use super::Origin;

fn table(text: &str) -> toml::Table {
	toml::from_str(text).unwrap()
}

#[test]
fn present_dotted_key_is_file() {
	let table = table("[run]\nage = \"1d\"\n");
	assert_eq!(Origin::of("run.age", &table), Origin::File);
}

#[test]
fn absent_key_is_default() {
	let table = table("[run]\n");
	assert_eq!(Origin::of("run.age", &table), Origin::Default);
	assert_eq!(Origin::of("greeting.name", &table), Origin::Default);
}

#[test]
fn section_that_is_not_a_table_is_default() {
	let table = table("run = 1\n");
	assert_eq!(Origin::of("run.age", &table), Origin::Default);
}

#[test]
fn top_level_key_is_found() {
	let table = table("age = \"1d\"\n");
	assert_eq!(Origin::of("age", &table), Origin::File);
}
